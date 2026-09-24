use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_shift::CareListShift;
use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-service-user-shift", axum::routing::post(list_service_user_shift))
}

#[utoipa::path(
    post,
    path = "/list-service-user-shift",
    tag = "care",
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
pub(crate) async fn list_service_user_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let user = crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let target = crate::user::get_user::handle::get_user(state.database.user_list_user(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no user {id}"))
        })?;
    let management = user.user_type == UserListUser::USER_TYPE_MANAGEMENT && target.company_id().is_some() && user.company_id() == target.company_id();
    if !management && user.id != target.id {
        span.record("status", 403).record("message", "only the owner or management may read a service user's shifts");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a service user's shifts".to_string()));
    }
    let shifts = super::handle::list_service_user_shift(state.database.care_list_shift(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(shifts.as_ptr() as *const u8, shifts.len() * std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
