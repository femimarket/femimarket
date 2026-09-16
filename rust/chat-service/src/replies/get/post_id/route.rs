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
pub(crate) async fn post_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(post_id): Path<String>,
) -> Result<Json<Vec<Reply>>, (StatusCode, String)> {
    user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;
    super::handle::post_id(&state.pool, &post_id)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
