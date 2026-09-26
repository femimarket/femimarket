use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_my_rota_shift::CareListMyRotaShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-my-rota-shift", axum::routing::get(list_my_rota_shift))
}

#[utoipa::path(
    get,
    path = "/list-my-rota-shift",
    tag = "care",
    security(("bearer" = [])),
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
pub(crate) async fn list_my_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = crate::user::get_me::handle::get_me(state.database.as_ref(), bearer.token())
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
    let my_rota_shifts = super::handle::list_my_rota_shift(state.database.as_ref(), state.database.as_ref(), state.database.as_ref(), user.id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(my_rota_shifts.as_ptr() as *const u8, my_rota_shifts.len() * std::mem::size_of::<CareListMyRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
