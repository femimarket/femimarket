use super::*;
pub async fn web(
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
) -> Result<Router, Box<dyn std::error::Error>> {
    let metadata = tokio::fs::metadata(web_dir)
        .await
        .map_err(|error| format!("{}: {error}", web_dir.display()))?;
    if !metadata.is_dir() {
        return Err(format!("{}: not a directory", web_dir.display()).into());
    }
    let metadata = tokio::fs::metadata(media_dir)
        .await
        .map_err(|error| format!("{}: {error}", media_dir.display()))?;
    if !metadata.is_dir() {
        return Err(format!("{}: not a directory", media_dir.display()).into());
    }
    Ok(
        Router::new()
            .fallback_service(
                ServeDir::new(web_dir)
                    .fallback(
                        ServeDir::new(media_dir)
                            .fallback(ServeFile::new(web_dir.join("index.html"))),
                    ),
            )
            .layer(
                SetResponseHeaderLayer::overriding(
                    HeaderName::from_static("document-isolation-policy"),
                    HeaderValue::from_static("isolate-and-credentialless"),
                ),
            ),
    )
}
