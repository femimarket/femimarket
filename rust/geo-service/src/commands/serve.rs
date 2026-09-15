use axum::Router;
use std::sync::Arc;
use tokio_postgres::Client;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub client: Arc<Client>,
    pub user_url: String,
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
    paths(crate::postcodes::get::postcode::route::postcode),
    components(schemas(crate::country::Country)),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;

pub async fn start_server(database_url: &str, user_url: &str) -> Result<Router, Box<dyn std::error::Error>> {
    tracing::info!("Starting server");
    let (client, connection) = tokio_postgres::connect(database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    Ok(Router::new()
        .merge(crate::postcodes::route::route())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(AppState { client: Arc::new(client), user_url: user_url.to_string() }))
}

pub async fn serve(database_url: &str, user_url: &str, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app = start_server(database_url, user_url).await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
