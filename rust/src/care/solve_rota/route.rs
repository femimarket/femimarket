use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::db_service::DbService;
use crate::user::list_org_link::UserListOrgLink;
use crate::user::list_org_link::KIND_USER_LIST_ORG_LINK;
use crate::care::solve_rota::CareSolveRotaDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/solve-rota", axum::routing::post(solve_rota))
}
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
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    if body.len() != 64 {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
                        body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let care_solve_rota_dto: CareSolveRotaDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareSolveRotaDto)
    };
    let user = crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may solve a rota",
        )
        .await?;
    let mut wanted: UserListOrgLink = unsafe { std::mem::zeroed() };
    wanted.b_id = user.id;
    wanted.b_kind = UserListOrgLink::B_KIND_USER;
    let mut found: [std::mem::MaybeUninit<UserListOrgLink>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = state
        .database
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |org_link: &UserListOrgLink| {
                org_link
                    .passes_filter(
                        &wanted,
                        (UserListOrgLink::OP_EQ as u64)
                            << (3 * UserListOrgLink::FIELD_B_ID)
                            | (UserListOrgLink::OP_EQ as u64)
                                << (3 * UserListOrgLink::FIELD_B_KIND),
                    )
            },
            &mut found,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    let org_id = found[..count]
        .first()
        .map(|org_link| unsafe { org_link.assume_init_read() }.org_id)
        .ok_or_else(|| {
            span.record("status", 403)
                .record("message", "only management may solve a rota");
            (StatusCode::FORBIDDEN, "only management may solve a rota")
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
            care_solve_rota_dto.id,
            care_solve_rota_dto.availability,
            state.weight_solver_max_seconds,
            state.weight_solver_workers,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            rota_shifts.as_ptr() as *const u8,
            rota_shifts.len() * 64,
        )
    };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
