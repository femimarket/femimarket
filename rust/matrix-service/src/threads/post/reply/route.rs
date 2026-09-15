use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use super::ThreadPostReply;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/threads/reply", axum::routing::post(reply))
}

#[utoipa::path(
    post,
    path = "/threads/reply",
    tag = "threads",
    request_body = ThreadPostReply,
    responses((status = OK, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn reply(State(state): State<AppState>, Json(body): Json<ThreadPostReply>) -> Result<Json<String>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&body.user_id));
    let thread = crate::threads::get::post_id::handle::post_id(&state.pool, &body.post_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", "no thread for post");
            (StatusCode::NOT_FOUND, format!("no thread for post {}", body.post_id))
        })?;
    super::handle::reply(&state, &thread, body)
        .await
        .map(|event_id| {
            span.record("status", 200);
            Json(event_id)
        })
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })
}
