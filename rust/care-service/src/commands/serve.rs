use crate::rota;
use crate::shifts;
use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware::Next;
use axum::response::Response;
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub db_service: db_service::graph::GraphDbService,
    pub id_service: id_service::graph::GraphIdService,
    pub user_url: String,
    pub geo_database_url: String,
    pub motis_url: String,
}

async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let ip = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("?")
        .to_string();
    let host = request
        .headers()
        .get("x-forwarded-host")
        .or_else(|| request.headers().get(axum::http::header::HOST))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(':').next())
        .map(str::trim)
        .unwrap_or("?")
        .to_string();

    let start = Instant::now();
    let response = next.run(request).await;
    let duration_ms = start.elapsed().as_millis();
    let status = response.status();

    match status.is_client_error() || status.is_server_error() {
        true => {
            let (parts, body) = response.into_parts();
            let bytes = axum::body::to_bytes(body, usize::MAX)
                .await
                .unwrap_or_default();
            let error = String::from_utf8_lossy(&bytes);
            match status.is_server_error() {
                true => tracing::event!(
                    tracing::Level::ERROR,
                    path = %uri, host = %host, method = %method,
                    status = status.as_u16(), duration_ms, ip = %ip,
                    error = %error,
                ),
                false => tracing::event!(
                    tracing::Level::WARN,
                    path = %uri, host = %host, method = %method,
                    status = status.as_u16(), duration_ms, ip = %ip,
                    error = %error,
                ),
            }
            Response::from_parts(parts, axum::body::Body::from(bytes))
        }
        false => {
            tracing::event!(
                tracing::Level::INFO,
                path = %uri, host = %host, method = %method,
                status = status.as_u16(), duration_ms, ip = %ip,
            );
            response
        }
    }
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    shifts::list_shifts::route::list_shifts,
    shifts::list_service_user_shifts::route::list_service_user_shifts,
    shifts::get_shift::route::get_shift,
    shifts::list_nearby_shifts::route::list_nearby_shifts,
    shifts::get_rota::route::get_rota,
    shifts::get_my_rota::route::get_my_rota,
    shifts::update_status::route::update_status,
    shifts::update_rule::route::update_rule,
    rota::create::route::create,
    rota::solve::route::solve,
    rota::assign_shifts::route::assign_shifts,
))]
pub struct ApiDoc;

pub async fn start_server(
    db_service: db_service::graph::GraphDbService,
    id_service: id_service::graph::GraphIdService,
    user_url: &str,
    geo_database_url: &str,
    motis_url: &str,
) -> Result<Router, Box<dyn std::error::Error>> {
    tracing::info!("Starting server");
    Ok(Router::new()
        .merge(shifts::route::route())
        .merge(rota::route::route())
        .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(axum::middleware::from_fn(log_requests))
        .with_state(AppState {
            db_service,
            id_service,
            user_url: user_url.to_string(),
            geo_database_url: geo_database_url.to_string(),
            motis_url: motis_url.to_string(),
        }))
}

pub async fn serve(
    db_service: db_service::graph::GraphDbService,
    id_service: id_service::graph::GraphIdService,
    user_url: &str,
    geo_database_url: &str,
    motis_url: &str,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let app = start_server(
        db_service,
        id_service,
        user_url,
        geo_database_url,
        motis_url,
    )
    .await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
