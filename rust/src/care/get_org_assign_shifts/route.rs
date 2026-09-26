use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use std::collections::HashMap;

use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser;
use crate::care::list_assigned_to::CareListAssignedTo;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-org-assign-shifts", axum::routing::get(get_org_assign_shifts))
}

#[utoipa::path(
    get,
    path = "/get-org-assign-shifts",
    tag = "care",
    params(("org_id" = u64, Query)),
    security(("bearer" = [])),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn get_org_assign_shifts(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let org_id: u64 = query
        .get("org_id")
        .ok_or_else(|| {
            span.record("status", 400).record("message", "org_id is required");
            (StatusCode::BAD_REQUEST, "org_id is required".to_string())
        })?
        .parse()
        .map_err(|error| {
            span.record("status", 400).record("message", tracing::field::display(&error));
            (StatusCode::BAD_REQUEST, format!("org_id is not a number: {error}"))
        })?;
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
    if user.user_type != UserListUser::USER_TYPE_MANAGEMENT || user.company_id() != Some(org_id) {
        span.record("status", 403).record("message", "only management of the org may read its assignments");
        return Err((StatusCode::FORBIDDEN, "only management of the org may read its assignments".to_string()));
    }
    let records = super::handle::get_org_assign_shifts(state.database.as_ref(), state.database.as_ref(), state.database.as_ref(), org_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(records.as_ptr() as *const u8, records.len() * std::mem::size_of::<CareListAssignedTo>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
