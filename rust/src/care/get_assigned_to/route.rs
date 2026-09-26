use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use std::collections::HashMap;

use crate::care::list_assigned_to::CareListAssignedTo;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-assigned-to", axum::routing::get(get_assigned_to))
}

#[utoipa::path(
    get,
    path = "/get-assigned-to",
    tag = "care",
    params(("assigned_to_id" = u64, Query)),
    security(("bearer" = [])),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn get_assigned_to(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let assigned_to_id: u64 = query
        .get("assigned_to_id")
        .ok_or_else(|| {
            span.record("status", 400).record("message", "assigned_to_id is required");
            (StatusCode::BAD_REQUEST, "assigned_to_id is required".to_string())
        })?
        .parse()
        .map_err(|error| {
            span.record("status", 400).record("message", tracing::field::display(&error));
            (StatusCode::BAD_REQUEST, format!("assigned_to_id is not a number: {error}"))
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
    let assigned_to = super::handle::get_assigned_to(state.database.as_ref(), assigned_to_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&assigned_to_id));
            (StatusCode::NOT_FOUND, format!("no assigned_to {assigned_to_id}"))
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&assigned_to as *const CareListAssignedTo as *const u8, std::mem::size_of::<CareListAssignedTo>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
