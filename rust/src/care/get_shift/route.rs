use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-shift/{shift_id}", axum::routing::get(get_shift))
}

#[utoipa::path(
    get,
    path = "/get-shift/{shift_id}",
    tag = "care",
    params(("shift_id" = u64, Path)),
    security(("bearer" = [])),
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
pub(crate) async fn get_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(shift_id): Path<u64>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::get_me::handle::get_me(state.database.as_ref(), bearer.token())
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
    let shift = super::handle::get_shift(state.database.as_ref(), shift_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&shift_id));
            (StatusCode::NOT_FOUND, format!("no shift {shift_id}"))
        })?;
    let service_user = crate::user::get_user::handle::get_user(state.database.as_ref(), shift.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&shift.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", shift.user_id))
        })?;
    let management = user.user_type == UserListUser::USER_TYPE_MANAGEMENT && service_user.company_id().is_some() && user.company_id() == service_user.company_id();
    if !management && user.id != shift.user_id {
        span.record("status", 403).record("message", "only the owner or management may read a shift");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a shift".to_string()));
    }
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&shift as *const CareListShift as *const u8, std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
