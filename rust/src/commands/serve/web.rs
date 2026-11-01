use super::*;
pub async fn web(
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
    care_state: AppState,
    music_state: AppState,
    timesheet_state: AppState,
    rota_state: AppState,
    asset_state: AppState,
) -> Result<Router, &'static str> {
    let metadata = tokio::fs::metadata(web_dir).await.map_err(|error| {
        tracing::error!(path = % web_dir.display(), % error, "folder");
        "the web folder could not be read"
    })?;
    if !metadata.is_dir() {
        tracing::error!(path = % web_dir.display(), "not a directory");
        return Err("the web folder is not a directory");
    }
    let metadata = tokio::fs::metadata(media_dir).await.map_err(|error| {
        tracing::error!(path = % media_dir.display(), % error, "folder");
        "the media folder could not be read"
    })?;
    if !metadata.is_dir() {
        tracing::error!(path = % media_dir.display(), "not a directory");
        return Err("the media folder is not a directory");
    }
    let media = Router::new()
        .fallback_service(
            ServeDir::new(media_dir).fallback(ServeFile::new(web_dir.join("index.html"))),
        )
        .layer(axum::middleware::from_fn(
            move |request: Request, next: Next| {
                gatekeep_media(
                    care_state.clone(),
                    music_state.clone(),
                    timesheet_state.clone(),
                    rota_state.clone(),
                    asset_state.clone(),
                    request,
                    next,
                )
            },
        ));
    Ok(Router::new()
        .fallback_service(ServeDir::new(web_dir).fallback(media))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("document-isolation-policy"),
            HeaderValue::from_static("isolate-and-credentialless"),
        )))
}
