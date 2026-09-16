use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::shifts::put::status::ShiftPutStatus;
use crate::shifts::Shift;
use crate::users::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/{id}/status", axum::routing::put(status))
}

#[utoipa::path(
    put,
    path = "/shifts/{id}/status",
    tag = "shifts",
    params(("id" = String, Path)),
    request_body = ShiftPutStatus,
    responses((status = OK, body = Shift), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn status(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<String>,
    Json(body): Json<ShiftPutStatus>,
) -> Result<Json<Shift>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let target = crate::shifts::get::id::handle::id(&state.pool, &id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    if user.user_type != UserType::Management || user.company_id.as_deref() != Some(target.parent_id.as_str()) {
        span.record("status", 403).record("message", "only management may set a shift status");
        return Err((StatusCode::FORBIDDEN, "only management may set a shift status".to_string()));
    }
    super::handle::status(&state.pool, id.clone(), user.id.clone(), body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|shift| {
            span.record("status", 200);
            Json(shift)
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })
}
