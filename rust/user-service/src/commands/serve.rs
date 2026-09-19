use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware::Next;
use axum::response::Response;
use axum::Router;
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub db: surrealdb::Surreal<surrealdb::engine::any::Any>,
    pub db_service: db_service::surreal::SurrealDbService,
    pub lock: std::sync::Arc<tokio::sync::Mutex<()>>,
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
            let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap_or_default();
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

pub struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi.components.get_or_insert_default().add_security_scheme(
            "bearer",
            utoipa::openapi::security::SecurityScheme::Http(
                utoipa::openapi::security::HttpBuilder::new()
                    .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                    .build(),
            ),
        );
    }
}

#[derive(utoipa::OpenApi)]
#[openapi(
    servers((url = "https://femi.market/api/user")),
    paths(
        crate::users::post::service_users::route::service_users,
        crate::users::post::companies::route::companies,
        crate::users::post::login_anonymously::route::login_anonymously,
        crate::users::put::id::route::id,
        crate::users::put::date_of_birth::route::date_of_birth,
        crate::users::put::address::route::address,
        crate::users::get::list::route::list,
        crate::users::get::me::route::me,
        crate::users::get::service_users::route::service_users,
        crate::users::get::staffs::route::staffs,
        crate::users::get::candidates::route::candidates,
        crate::users::get::companies::route::companies,
        crate::users::get::id::route::id,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;

pub async fn start_server(db: surrealdb::Surreal<surrealdb::engine::any::Any>) -> Result<Router, Box<dyn std::error::Error>> {
    tracing::info!("Starting server");
    Ok(Router::new()
        .merge(crate::users::route::route())
        .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(axum::middleware::from_fn(log_requests))
        .with_state(AppState { db_service: db_service::surreal::SurrealDbService::new(db.clone()), db, lock: std::sync::Arc::new(tokio::sync::Mutex::new(())) }))
}

pub async fn serve(db: surrealdb::Surreal<surrealdb::engine::any::Any>, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app = start_server(db).await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
