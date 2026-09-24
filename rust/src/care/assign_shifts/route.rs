use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::rota::Rota;
use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/assign-shifts", axum::routing::post(assign_shifts))
}

#[utoipa::path(
    post,
    path = "/assign-shifts",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn assign_shifts(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let id_stride = std::mem::size_of::<u64>();
    let expected_stride = std::mem::size_of::<CareListShift>();
    if body.len() < id_stride || (body.len() - id_stride) % expected_stride != 0 {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected {id_stride} + n x {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let shifts = body[id_stride..]
        .chunks_exact(expected_stride)
        .map(|chunk| unsafe { std::ptr::read_unaligned(chunk.as_ptr() as *const CareListShift) })
        .collect::<Vec<_>>();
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
    user.company_id().filter(|_| user.user_type == UserListUser::USER_TYPE_MANAGEMENT).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may assign shifts");
        (StatusCode::FORBIDDEN, "only management may assign shifts".to_string())
    })?;
    let rota = super::handle::assign_shifts(state.database.care_list_rota(), state.database.care_list_assigned_to(), id, shifts)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota {id}"))
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&rota as *const Rota as *const u8, std::mem::size_of::<Rota>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
