use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser as User;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-user", axum::routing::post(get_user))
}

#[utoipa::path(
    post,
    path = "/get-user",
    tag = "users",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn get_user(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let expected_stride = std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let caller = crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let user = super::handle::get_user(state.database.user_list_user(), id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no user {id}")))?;
    let management = caller.user_type == User::USER_TYPE_MANAGEMENT;
    if !management && caller.id != user.id {
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a user".to_string()));
    }
    let bytes = unsafe { std::slice::from_raw_parts(&user as *const User as *const u8, std::mem::size_of::<User>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
