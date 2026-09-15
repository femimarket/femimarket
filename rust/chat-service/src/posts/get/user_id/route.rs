use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use user_service::users::route::Me;

use crate::commands::serve::AppState;
use crate::posts::Post;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/posts/{user_id}", axum::routing::get(user_id))
}

#[utoipa::path(
    get,
    path = "/posts/{user_id}",
    tag = "posts",
    params(("user_id" = String, Path)),
    responses((status = OK, body = Vec<Post>), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn user_id(State(state): State<AppState>, _me: Me, Path(user_id): Path<String>) -> Result<Json<Vec<Post>>, (StatusCode, String)> {
    super::handle::user_id(&state.pool, &user_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
