use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use super::ShiftGetRota;
use crate::commands::serve::AppState;
use crate::users::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route("/shifts/rota", axum::routing::get(rota))
        .merge(super::my_rota::route::route())
}

#[utoipa::path(
    get,
    path = "/shifts/rota",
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
pub(crate) async fn rota(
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
    if user.user_type != UserType::Management {
        span.record("status", 403).record("message", "only management may read the rota");
        return Err((StatusCode::FORBIDDEN, "only management may read the rota".to_string()));
    }
    super::handle::rota(&state.db_service)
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
