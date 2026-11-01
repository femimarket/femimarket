use crate::commands::serve::AppState;
use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;

pub fn route() -> Router<AppState> {
    Router::new()
        .route("/splash-homecare", axum::routing::get(page))
        .route("/splash-homecare/{name}", axum::routing::get(file))
}

#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "served the homecare page",
    ),
)]
pub async fn page() -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let source = tokio::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/splash_homecare/splash_homecare.hcl"
    ))
    .await
    .map_err(|error| {
        span.record("status", 500)
            .record("message", tracing::field::display(&error));
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the page could not be read",
        )
    })?;
    let mut page = Vec::new();
    crate::core::hcl::command(&source, &mut page).map_err(|error| {
        span.record("status", 500).record("message", error);
        (StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    let body = axum::body::Body::from(page);
    let response = axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "application/hcl+json")
        .body(body)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the answer could not be built",
            )
        })?;
    span.record("status", 200);
    Ok(response)
}

#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "served a homecare picture",
    ),
)]
pub async fn file(
    request: Request,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let name = request
        .uri()
        .path()
        .rsplit('/')
        .next()
        .ok_or((StatusCode::NOT_FOUND, "this address names no file"))?;
    if !(name.ends_with(".png") || name.ends_with(".jpg") || name.ends_with(".mp4")) {
        span.record("status", 404).record(
            "message",
            "only the page's png, jpg and mp4 files are served",
        );
        return Err((
            StatusCode::NOT_FOUND,
            "only the page's png, jpg and mp4 files are served",
        ));
    }
    let mut path_bytes = [0u8; 1100];
    let mut unwritten = &mut path_bytes[..];
    std::io::Write::write_fmt(
        &mut unwritten,
        format_args!("{}/src/splash_homecare/{name}", env!("CARGO_MANIFEST_DIR")),
    )
    .map_err(|_| {
        (
            StatusCode::NOT_FOUND,
            "the picture's path is longer than 1,100 bytes",
        )
    })?;
    let written = 1100 - unwritten.len();
    let path = std::str::from_utf8(&path_bytes[..written])
        .map_err(|_| (StatusCode::NOT_FOUND, "the picture's path is not utf-8"))?;
    let response =
        match tower::ServiceExt::oneshot(tower_http::services::ServeFile::new(path), request).await
        {
            Ok(response) => response,
            Err(never) => match never {},
        };
    span.record("status", response.status().as_u16());
    Ok(response.map(axum::body::Body::new))
}
