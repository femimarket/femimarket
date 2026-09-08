pub async fn serve(root: &std::path::Path, php_fpm: &str, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app = crate::server::start_server(root, php_fpm).await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await?;
    Ok(())
}
