use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_rota_shift::CareListRotaShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-rota-shift", axum::routing::get(list_rota_shift))
}

#[utoipa::path(
    get,
    path = "/list-rota-shift",
    tag = "care",
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::middleware::require_management(state.database.as_ref(), bearer.token(), &span, "only management may read the rota shifts").await?;
    let company_id = user.company_id().ok_or_else(|| {
        span.record("status", 403).record("message", "only management may read the rota shifts");
        (StatusCode::FORBIDDEN, "only management may read the rota shifts".to_string())
    })?;
    let rota_shifts = super::handle::list_rota_shift(state.database.as_ref(), state.database.as_ref(), state.database.as_ref(), company_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * std::mem::size_of::<CareListRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
