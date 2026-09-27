use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_rota_shift::CareListRotaShift;
use crate::care::solve_rota::CareSolveRota;
use crate::commands::serve::AppState;
use crate::user::list_org_link::UserListOrgLink;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/solve-rota", axum::routing::post(solve_rota))
}

#[utoipa::path(
    post,
    path = "/solve-rota",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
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
    let expected_stride = std::mem::size_of::<CareSolveRota>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_solve_rota: CareSolveRota = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareSolveRota) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may solve a rota").await?;
    let mut wanted: UserListOrgLink = unsafe { std::mem::zeroed() };
    wanted.b_id = user.id;
    wanted.b_kind = UserListOrgLink::B_KIND_USER;
    let org_links = crate::user::list_org_link::handle::list_org_link(
        state.database.as_ref(),
        &wanted,
        (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_ID) | (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_KIND),
    )
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", tracing::field::display(&error));
        (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    })?;
    let org_id = org_links.first().map(|org_link| org_link.org_id).ok_or_else(|| {
        span.record("status", 403).record("message", "only management may solve a rota");
        (StatusCode::FORBIDDEN, "only management may solve a rota".to_string())
    })?;
    let rota_shifts = super::handle::solve_rota(
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        state.database.as_ref(),
        &state.motis_url,
        org_id,
        care_solve_rota.id,
        care_solve_rota.availability,
        state.weight_solver_max_seconds,
        state.weight_solver_workers,
    )
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", tracing::field::display(&error));
        (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * std::mem::size_of::<CareListRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
