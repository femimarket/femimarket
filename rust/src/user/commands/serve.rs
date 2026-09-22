use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware::Next;
use axum::response::Response;
use axum::Router;
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub db_service: db_service::graph::GraphDbService,
    pub id_service: id_service::graph::GraphIdService,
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
        crate::users::create_service_user::route::create_service_user,
        crate::users::create_company::route::create_company,
        crate::users::login_anonymously::route::login_anonymously,
        crate::users::update_user::route::update_user,
        crate::users::update_date_of_birth::route::update_date_of_birth,
        crate::users::update_address::route::update_address,
        crate::users::list_users::route::list_users,
        crate::users::get_me::route::get_me,
        crate::users::list_service_users::route::list_service_users,
        crate::users::list_staffs::route::list_staffs,
        crate::users::list_candidates::route::list_candidates,
        crate::users::list_companies::route::list_companies,
        crate::users::get_user::route::get_user,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;

pub async fn start_server(db_service: db_service::graph::GraphDbService, id_service: id_service::graph::GraphIdService) -> Result<Router, Box<dyn std::error::Error>> {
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
        .with_state(AppState { db_service, id_service }))
}

pub async fn serve(db_service: db_service::graph::GraphDbService, id_service: id_service::graph::GraphIdService, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app = start_server(db_service, id_service).await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
