use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_rota_shift::CareListRotaShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-org-rota-shift/{org_id}", axum::routing::get(list_org_rota_shift))
}

#[utoipa::path(
    get,
    path = "/list-org-rota-shift/{org_id}",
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
pub(crate) async fn list_org_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(org_id): Path<u64>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::middleware::require_management(state.database.as_ref(), bearer.token(), &span, "only management of the org may read its rota shifts").await?;
    if user.company_id() != Some(org_id) {
        span.record("status", 403).record("message", "only management of the org may read its rota shifts");
        return Err((StatusCode::FORBIDDEN, "only management of the org may read its rota shifts".to_string()));
    }
    let rota_shifts = super::handle::list_org_rota_shift(state.database.as_ref(), state.database.as_ref(), state.database.as_ref(), org_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * std::mem::size_of::<CareListRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
