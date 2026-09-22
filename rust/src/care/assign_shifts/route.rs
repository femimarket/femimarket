use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::rota::Rota;
use crate::care::shifts::Shift;
use crate::user::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/assign-shifts/{id}", axum::routing::post(assign_shifts))
}

#[utoipa::path(
    post,
    path = "/assign-shifts/{id}",
    tag = "care",
    params(("id" = i64, Path)),
    request_body = Vec<Shift>,
    responses((status = OK, body = Rota), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn assign_shifts(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
    Json(shifts): Json<Vec<Shift>>,
) -> Result<Json<Rota>, (StatusCode, String)> {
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
    user.company_id.filter(|_| user.user_type == UserType::Management).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may assign shifts");
        (StatusCode::FORBIDDEN, "only management may assign shifts".to_string())
    })?;
    super::handle::assign_shifts(&state.db_service, id, shifts)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|rota| {
            span.record("status", 200);
            Json(rota)
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota {id}"))
        })
}
