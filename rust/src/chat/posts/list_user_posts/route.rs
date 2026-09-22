use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::chat::posts::Post;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/posts/{user_id}/list-user-posts", axum::routing::get(list_user_posts))
}

#[utoipa::path(
    get,
    path = "/posts/{user_id}/list-user-posts",
    tag = "posts",
    params(("user_id" = i64, Path)),
    responses((status = OK, body = Vec<Post>), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_user_posts(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(user_id): Path<i64>,
) -> Result<Json<Vec<Post>>, (StatusCode, String)> {
    crate::user::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    super::handle::list_user_posts(&state.db_service, user_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
