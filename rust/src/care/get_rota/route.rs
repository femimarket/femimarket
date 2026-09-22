use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use super::CareGetRota;
use crate::commands::serve::AppState;
use crate::user::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-rota", axum::routing::get(get_rota))
}

#[utoipa::path(
    get,
    path = "/get-rota",
    tag = "care",
    responses((status = OK, body = Vec<CareGetRota>), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn get_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Vec<CareGetRota>>, (StatusCode, String)> {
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
    let company_id = user.company_id.filter(|_| user.user_type == UserType::Management).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may read the rota");
        (StatusCode::FORBIDDEN, "only management may read the rota".to_string())
    })?;
    super::handle::get_rota(&state.db_service, company_id)
        .await
        .map(|rota| {
            span.record("status", 200);
            Json(rota)
        })
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })
}
