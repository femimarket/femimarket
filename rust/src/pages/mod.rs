use axum::body::Body;
use axum::http::{StatusCode, header};

// The pages, one file per URL: /care/rota is conf/ui/care/rota.hcl and / is conf/ui/index.hcl.
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/conf/ui");

// A GET no route answers is a page, as on a web server: the page at its path, parsed, so the app draws it with no
// second request; else the not-found page with 404. A name with an extension is a file a page shows, kept next to
// it (care/login/care-why.png), and is served as it is.
#[tracing::instrument(
    name = "page",
    skip_all,
    fields(
        path = %request.uri().path(),
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "served a page",
    ),
)]
pub async fn page(
    request: axum::extract::Request,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let path = request.uri().path().trim_matches('/');
    let name = if path.is_empty() { "index" } else { path };
    let safe = !name
        .split('/')
        .any(|part| part.is_empty() || part.starts_with('.'));
    if safe
        && name
            .rsplit('/')
            .next()
            .is_some_and(|last| last.contains('.'))
    {
        let file = format!("{DIR}/{name}");
        let served =
            match tower::ServiceExt::oneshot(tower_http::services::ServeFile::new(file), request)
                .await
            {
                Ok(served) => served,
                Err(never) => match never {},
            };
        span.record("status", served.status().as_u16());
        return Ok(served.map(Body::new));
    }
    let file = format!("{DIR}/{name}.hcl");
    let found = safe
        && tokio::fs::metadata(&file)
            .await
            .is_ok_and(|metadata| metadata.is_file());
    let (status, file) = if found {
        (StatusCode::OK, file)
    } else {
        (StatusCode::NOT_FOUND, format!("{DIR}/not-found.hcl"))
    };
    let source = tokio::fs::read_to_string(&file).await.map_err(|error| {
        span.record("status", 500)
            .record("message", tracing::field::display(&error));
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the page could not be read",
        )
    })?;
    let mut tree = Vec::new();
    crate::core::hcl::command(&source, &mut tree).map_err(|error| {
        span.record("status", 500).record("message", error);
        (StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    let body = Body::from(tree);
    let response = axum::response::Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/hcl+json")
        .body(body)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the answer could not be built",
            )
        })?;
    span.record("status", status.as_u16());
    Ok(response)
}
