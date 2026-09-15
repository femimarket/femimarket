use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use user_service::users::route::Me;

use crate::commands::serve::AppState;
use crate::replies::Reply;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/replies/{post_id}", axum::routing::get(post_id))
}

#[utoipa::path(
    get,
    path = "/replies/{post_id}",
    tag = "replies",
    params(("post_id" = String, Path)),
    responses((status = OK, body = Vec<Reply>), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn post_id(State(state): State<AppState>, _me: Me, Path(post_id): Path<String>) -> Result<Json<Vec<Reply>>, (StatusCode, String)> {
    super::handle::post_id(&state.pool, &post_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
