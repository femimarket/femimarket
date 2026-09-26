use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_shift::CareListShift;
use crate::commands::serve::AppState;
use crate::db_service::DbService;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/solve-rota", axum::routing::post(solve_rota))
}

#[utoipa::path(
    post,
    path = "/solve-rota",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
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
pub(crate) async fn solve_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let availability = body.to_vec();
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may solve a rota").await?;
    let user_list_user = state.database.id::<UserListUser>(user.id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&user.id));
            (StatusCode::NOT_FOUND, format!("no user {}", user.id))
        })?;
    let company_id = user_list_user.company_id().ok_or_else(|| {
        span.record("status", 403).record("message", "only management may solve a rota");
        (StatusCode::FORBIDDEN, "only management may solve a rota".to_string())
    })?;
    let shifts = super::handle::solve_rota(
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        &state.motis_url,
        company_id,
        availability,
    )
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", tracing::field::display(&error));
        (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(shifts.as_ptr() as *const u8, shifts.len() * std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
