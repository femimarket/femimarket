use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use crate::commands::serve::AppState;
use crate::threads::Thread;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/threads/{post_id}", axum::routing::get(post_id))
}

#[utoipa::path(
    get,
    path = "/threads/{post_id}",
    tag = "threads",
    params(("post_id" = String, Path)),
    responses((status = OK, body = Thread), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn post_id(State(state): State<AppState>, Path(post_id): Path<String>) -> Result<Json<Thread>, (StatusCode, String)> {
    super::handle::post_id(&state.pool, &post_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no thread for post {post_id}")))
}
