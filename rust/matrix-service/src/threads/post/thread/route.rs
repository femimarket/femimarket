use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use super::ThreadPostThread;
use crate::commands::serve::AppState;
use crate::threads::Thread;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/threads/thread", axum::routing::post(thread))
}

#[utoipa::path(
    post,
    path = "/threads/thread",
    tag = "threads",
    request_body = ThreadPostThread,
    responses((status = OK, body = Thread)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn thread(State(state): State<AppState>, Json(body): Json<ThreadPostThread>) -> Result<Json<Thread>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&body.user_id));
    super::handle::thread(&state, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|thread| {
            span.record("status", 200);
            Json(thread)
        })
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })
}
