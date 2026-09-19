use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::shifts::get::rota::ShiftGetRota;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/rota/my-rota", axum::routing::get(my_rota))
}

#[utoipa::path(
    get,
    path = "/shifts/rota/my-rota",
    tag = "shifts",
    responses((status = OK, body = Vec<ShiftGetRota>), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn my_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Vec<ShiftGetRota>>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    super::handle::my_rota(&state.db_service, user.id)
        .await
        .map(|shifts| {
            span.record("status", 200);
            Json(shifts)
        })
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })
}
