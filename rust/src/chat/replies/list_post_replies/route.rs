use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::chat::replies::Reply;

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
    crate::user::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    super::handle::list_post_replies(&state.db_service, post_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
