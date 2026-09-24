use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use super::CareGetRota;
use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-rota", axum::routing::get(get_rota))
}

#[utoipa::path(
    get,
    path = "/get-rota",
    tag = "care",
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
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
    let company_id = user.company_id().filter(|_| user.user_type == UserListUser::USER_TYPE_MANAGEMENT).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may read the rota");
        (StatusCode::FORBIDDEN, "only management may read the rota".to_string())
    })?;
    let care_get_rotas = super::handle::get_rota(state.database.user_list_user(), state.database.care_list_assigned_to(), state.database.care_list_shift(), company_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(care_get_rotas.as_ptr() as *const u8, care_get_rotas.len() * std::mem::size_of::<CareGetRota>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
