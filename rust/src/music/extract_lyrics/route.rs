use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/extract-lyrics", axum::routing::post(extract_lyrics))
}

#[utoipa::path(
    post,
    path = "/extract-lyrics",
    tag = "music",
    security(("bearer" = [])),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        id = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn extract_lyrics(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    if body.len() != std::mem::size_of::<u64>() {
        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 8 byte stride, got {}", body.len())));
        return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 8 byte stride"));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    span.record("id", id);
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may extract lyrics").await?;

    let lyrics = super::handle::extract_lyrics(&state, id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, "the lyrics could not be extracted")
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", "no lyrics to extract from this song");
            (StatusCode::NOT_FOUND, "no lyrics to extract from this song")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::from(lyrics)))
}
