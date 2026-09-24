use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::user::update_address::UserUpdateAddress;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/update-address", axum::routing::post(update_address))
}

#[utoipa::path(
    post,
    path = "/update-address",
    tag = "users",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn update_address(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<UserUpdateAddress>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let user_update_address: UserUpdateAddress = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const UserUpdateAddress) };
    let caller = crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&caller.id));
    if caller.user_type != UserListUser::USER_TYPE_MANAGEMENT && caller.id != user_update_address.id {
        span.record("status", 403).record("message", "management may set any address, everyone else only their own");
        return Err((StatusCode::FORBIDDEN, "management may set any address, everyone else only their own".to_string()));
    }
    let user = super::handle::update_address(state.database.user_list_user(), user_update_address.id, caller.id, user_update_address)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&user_update_address.id));
            (StatusCode::NOT_FOUND, format!("no user {}", user_update_address.id))
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&user as *const UserListUser as *const u8, std::mem::size_of::<UserListUser>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
