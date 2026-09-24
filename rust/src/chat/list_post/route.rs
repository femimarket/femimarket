use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::chat::list_user_post::ChatListUserPost;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-post", axum::routing::get(list_post))
}

#[utoipa::path(
    get,
    path = "/list-post",
    tag = "chat",
    security(("bearer" = [])),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_post(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let posts = super::handle::list_post(state.database.chat_list_post())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let bytes = unsafe { std::slice::from_raw_parts(posts.as_ptr() as *const u8, posts.len() * std::mem::size_of::<ChatListUserPost>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
