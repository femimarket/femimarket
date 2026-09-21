use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::rota::put::solve::RotaPutSolve;
use crate::rota::Rota;
use crate::users::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/rota/{id}/solve", axum::routing::put(solve))
}

#[utoipa::path(
    put,
    path = "/rota/{id}/solve",
    tag = "rota",
    params(("id" = i64, Path)),
    request_body = RotaPutSolve,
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
pub(crate) async fn solve(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
    Json(body): Json<RotaPutSolve>,
) -> Result<Json<Rota>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let company_id = user.company_id.filter(|_| user.user_type == UserType::Management).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may solve a rota");
        (StatusCode::FORBIDDEN, "only management may solve a rota".to_string())
    })?;
    super::handle::solve(&state.db_service, &state.geo_database_url, &state.motis_url, id, company_id, user.id, body)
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
