use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::chat::list_post_reply::ChatListPostReply;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-post-reply", axum::routing::post(list_post_reply))
}

#[utoipa::path(
    post,
    path = "/list-post-reply",
    tag = "chat",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_post_reply(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let expected_stride = std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
    }
    let post_id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let replies = super::handle::list_post_reply(state.database.chat_list_reply(), post_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let bytes = unsafe { std::slice::from_raw_parts(replies.as_ptr() as *const u8, replies.len() * std::mem::size_of::<ChatListPostReply>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
