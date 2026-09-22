use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::rota::create::RotaCreate;
use crate::rota::Rota;
use user_service::users::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/rota/create", axum::routing::post(create))
}

#[utoipa::path(
    post,
    path = "/rota/create",
    tag = "rota",
    request_body = RotaCreate,
    responses((status = OK, body = Rota), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn create(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Json(body): Json<RotaCreate>,
) -> Result<Json<Rota>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get_me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    if user.user_type != UserType::Management {
        span.record("status", 403).record("message", "only management may create a rota");
        return Err((StatusCode::FORBIDDEN, "only management may create a rota".to_string()));
    }
    let rota = super::handle::create(&state.db_service, &mut state.id_service.clone(), user.id, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })?;
    span.record("status", 200);
    Ok(Json(rota))
}
