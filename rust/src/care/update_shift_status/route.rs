use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_shift::CareListShift;
use crate::care::update_shift_status::CareUpdateShiftStatus;
use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/update-shift-status", axum::routing::post(update_shift_status))
}

#[utoipa::path(
    post,
    path = "/update-shift-status",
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
pub(crate) async fn update_shift_status(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareUpdateShiftStatus>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_update_shift_status: CareUpdateShiftStatus = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareUpdateShiftStatus) };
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
    let target = crate::care::get_shift::handle::get_shift(state.database.care_list_shift(), care_update_shift_status.id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_update_shift_status.id));
            (StatusCode::NOT_FOUND, format!("no shift {}", care_update_shift_status.id))
        })?;
    if user.user_type != UserListUser::USER_TYPE_MANAGEMENT || user.company_id() != Some(target.company_id) {
        span.record("status", 403).record("message", "only management may set a shift status");
        return Err((StatusCode::FORBIDDEN, "only management may set a shift status".to_string()));
    }
    let shift = super::handle::update_shift_status(state.database.care_list_shift(), care_update_shift_status.id, user.id, care_update_shift_status)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_update_shift_status.id));
            (StatusCode::NOT_FOUND, format!("no shift {}", care_update_shift_status.id))
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&shift as *const CareListShift as *const u8, std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
