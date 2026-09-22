use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::shifts::update_status::ShiftUpdateStatus;
use crate::care::shifts::Shift;
use crate::user::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/{id}/update-status", axum::routing::post(update_status))
}

#[utoipa::path(
    post,
    path = "/shifts/{id}/update-status",
    tag = "shifts",
    params(("id" = i64, Path)),
    request_body = ShiftUpdateStatus,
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
pub(crate) async fn update_status(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
    Json(body): Json<ShiftUpdateStatus>,
) -> Result<Json<Shift>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::get_me::handle::get_me(&state.db_service, bearer.token())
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
    let target = crate::care::shifts::get_shift::handle::get_shift(&state.db_service, id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    if user.user_type != UserType::Management || user.company_id != Some(target.company_id) {
        span.record("status", 403).record("message", "only management may set a shift status");
        return Err((StatusCode::FORBIDDEN, "only management may set a shift status".to_string()));
    }
    super::handle::update_status(&state.db_service, id, user.id, body)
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
