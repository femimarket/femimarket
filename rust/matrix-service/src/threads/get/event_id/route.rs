use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use crate::commands::serve::AppState;
use crate::threads::Thread;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/threads/event-id/{event_id}", axum::routing::get(event_id))
}

#[utoipa::path(
    get,
    path = "/threads/event-id/{event_id}",
    tag = "threads",
    params(("event_id" = String, Path)),
    responses((status = OK, body = Thread), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn event_id(State(state): State<AppState>, Path(event_id): Path<String>) -> Result<Json<Thread>, (StatusCode, String)> {
    super::handle::event_id(&state.pool, &event_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no thread for event {event_id}")))
}
