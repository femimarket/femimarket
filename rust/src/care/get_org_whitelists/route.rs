use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser;
use crate::care::list_whitelist::CareListWhitelist;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-org-whitelists/{org_id}", axum::routing::get(get_org_whitelists))
}

#[utoipa::path(
    get,
    path = "/get-org-whitelists/{org_id}",
    tag = "care",
    params(("org_id" = u64, Path)),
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
pub(crate) async fn get_org_whitelists(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(org_id): Path<u64>,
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
    if user.user_type != UserListUser::USER_TYPE_MANAGEMENT || user.company_id() != Some(org_id) {
        span.record("status", 403).record("message", "only management of the org may read its whitelists");
        return Err((StatusCode::FORBIDDEN, "only management of the org may read its whitelists".to_string()));
    }
    let records = super::handle::get_org_whitelists(state.database.as_ref(), state.database.as_ref(), state.database.as_ref(), org_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(records.as_ptr() as *const u8, records.len() * std::mem::size_of::<CareListWhitelist>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
