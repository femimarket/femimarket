use axum::Router;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

#[derive(utoipa::OpenApi)]
#[openapi(paths())]
pub struct ApiDoc;

pub async fn start_server(database_url: &str) -> Result<Router, Box<dyn std::error::Error>> {
    tracing::info!("Starting server");
    let (client, connection) = tokio_postgres::connect(database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    Ok(Router::new()
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(Arc::new(client)))
}
