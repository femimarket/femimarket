use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::replies::Reply;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/replies/{post_id}/list-post-replies", axum::routing::get(list_post_replies))
}

#[utoipa::path(
    get,
    path = "/replies/{post_id}/list-post-replies",
    tag = "replies",
    params(("post_id" = i64, Path)),
    responses((status = OK, body = Vec<Reply>), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_post_replies(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(post_id): Path<i64>,
) -> Result<Json<Vec<Reply>>, (StatusCode, String)> {
    user_service::users::get_me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;
    super::handle::list_post_replies(&state.db_service, post_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
