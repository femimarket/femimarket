use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use super::ShiftRota;
use crate::commands::serve::AppState;
use crate::user::User;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/get-rota", axum::routing::get(get_rota))
}

#[utoipa::path(
    get,
    path = "/shifts/get-rota",
    tag = "shifts",
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String)),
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
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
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
    if user.user_type != User::USER_TYPE_MANAGEMENT {
        span.record("status", 403).record("message", "only management may read the rota");
        return Err((StatusCode::FORBIDDEN, "only management may read the rota".to_string()));
    }
    let shift_rotas = super::handle::get_rota(state.database.user_list_user(), state.database.care_list_shift())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(shift_rotas.as_ptr() as *const u8, shift_rotas.len() * std::mem::size_of::<ShiftRota>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
