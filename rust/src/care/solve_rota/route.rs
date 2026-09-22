use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::shifts::Shift;
use crate::care::solve_rota::CareSolveRota;
use crate::user::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/solve-rota", axum::routing::post(solve_rota))
}

#[utoipa::path(
    post,
    path = "/solve-rota",
    tag = "care",
    request_body = CareSolveRota,
    responses((status = OK, body = Vec<Shift>), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn solve_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Json(body): Json<CareSolveRota>,
) -> Result<Json<Vec<Shift>>, (StatusCode, String)> {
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
    if user.user_type != UserType::Management {
        span.record("status", 403).record("message", "only management may solve a rota");
        return Err((StatusCode::FORBIDDEN, "only management may solve a rota".to_string()));
    }
    super::handle::solve_rota(body)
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
