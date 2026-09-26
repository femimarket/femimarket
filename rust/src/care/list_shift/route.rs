use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_shift::CareListShift;
use crate::commands::serve::AppState;
use crate::db_service::DbService;
use crate::user::list_user::UserListUser;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route("/list-shift", axum::routing::get(list_shift).post(post_list_shift).put(put_list_shift))
        .route("/list-shift/user-id", axum::routing::patch(patch_list_shift_user_id))
        .route("/list-shift/start-time", axum::routing::patch(patch_list_shift_start_time))
        .route("/list-shift/end-time", axum::routing::patch(patch_list_shift_end_time))
        .route("/list-shift/duration-mins", axum::routing::patch(patch_list_shift_duration_mins))
        .route("/list-shift/earliest-start", axum::routing::patch(patch_list_shift_earliest_start))
        .route("/list-shift/latest-start", axum::routing::patch(patch_list_shift_latest_start))
        .route("/list-shift/ideal-start", axum::routing::patch(patch_list_shift_ideal_start))
        .route("/list-shift/permissioned-from", axum::routing::patch(patch_list_shift_permissioned_from))
        .route("/list-shift/permissioned-to", axum::routing::patch(patch_list_shift_permissioned_to))
        .route("/list-shift/weight", axum::routing::patch(patch_list_shift_weight))
        .route("/list-shift/max-late-mins", axum::routing::patch(patch_list_shift_max_late_mins))
        .route("/list-shift/max-early-leave-min", axum::routing::patch(patch_list_shift_max_early_leave_min))
        .route("/list-shift/staffs-early-leave-count", axum::routing::patch(patch_list_shift_staffs_early_leave_count))
        .route("/list-shift/staffs-required", axum::routing::patch(patch_list_shift_staffs_required))
        .route("/list-shift/availability", axum::routing::patch(patch_list_shift_availability))
        .route("/list-shift/shift-type", axum::routing::patch(patch_list_shift_shift_type))
        .route("/list-shift/gender", axum::routing::patch(patch_list_shift_gender))
}

#[utoipa::path(
    get,
    path = "/list-shift",
    tag = "care",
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
pub(crate) async fn list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let mut wanted: CareListShift = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            let message = format!("FILTER_SIZE_MISMATCH: Expected exact 128 hex characters, got {}", filter.len());
            span.record("status", 400).record("message", tracing::field::display(&message));
            return Err((StatusCode::BAD_REQUEST, message));
        }
        hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut CareListShift as *mut u8, 64) }).map_err(|error| {
            let message = format!("filter: {error}");
            span.record("status", 400).record("message", tracing::field::display(&message));
            (StatusCode::BAD_REQUEST, message)
        })?;
    }
    let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const CareListShift as *const u8).add(8) as *const u64) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may read the shifts").await?;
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
    if user_list_user.company_id == 0 {
        span.record("status", 403).record("message", "only management may read the shifts");
        return Err((StatusCode::FORBIDDEN, "only management may read the shifts".to_string()));
    }
    let company_id = user_list_user.company_id;
    let shifts = super::handle::list_shift(state.database.as_ref(), state.database.as_ref(), company_id, &wanted, ops)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(shifts.as_ptr() as *const u8, shifts.len() * std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}

#[utoipa::path(
    post,
    path = "/list-shift",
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
pub(crate) async fn post_list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListShift>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_list_shift: CareListShift = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListShift) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may create shifts").await?;
    let service_user = state.database.id::<UserListUser>(care_list_shift.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_list_shift.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", care_list_shift.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may create shifts");
        return Err((StatusCode::FORBIDDEN, "only management may create shifts".to_string()));
    }
    let shift = super::handle::post_list_shift(state.database.as_ref(), care_list_shift)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&shift as *const CareListShift as *const u8, std::mem::size_of::<CareListShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}

#[utoipa::path(
    put,
    path = "/list-shift",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn put_list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListShift>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_list_shift: CareListShift = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListShift) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may update shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), care_list_shift.id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_list_shift.id));
            (StatusCode::NOT_FOUND, format!("no shift {}", care_list_shift.id))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may update shifts");
        return Err((StatusCode::FORBIDDEN, "only management may update shifts".to_string()));
    }
    super::handle::put_list_shift(state.database.as_ref(), care_list_shift)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_list_shift.id));
            (StatusCode::NOT_FOUND, format!("no shift {}", care_list_shift.id))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/user-id",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_user_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let user_id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_user_id(state.database.as_ref(), id, user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/start-time",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_start_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let start_time: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_start_time(state.database.as_ref(), id, start_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/end-time",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_end_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let end_time: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_end_time(state.database.as_ref(), id, end_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/duration-mins",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_duration_mins(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let duration_mins: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_duration_mins(state.database.as_ref(), id, duration_mins)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/earliest-start",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_earliest_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let earliest_start: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_earliest_start(state.database.as_ref(), id, earliest_start)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/latest-start",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_latest_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let latest_start: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_latest_start(state.database.as_ref(), id, latest_start)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/ideal-start",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_ideal_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let ideal_start: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_ideal_start(state.database.as_ref(), id, ideal_start)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/permissioned-from",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_permissioned_from(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let permissioned_from: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_permissioned_from(state.database.as_ref(), id, permissioned_from)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/permissioned-to",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_permissioned_to(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let permissioned_to: u16 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_permissioned_to(state.database.as_ref(), id, permissioned_to)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/weight",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_weight(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let weight: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_weight(state.database.as_ref(), id, weight)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/max-late-mins",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_max_late_mins(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let max_late_mins: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_max_late_mins(state.database.as_ref(), id, max_late_mins)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/max-early-leave-min",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_max_early_leave_min(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let max_early_leave_min: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_max_early_leave_min(state.database.as_ref(), id, max_early_leave_min)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/staffs-early-leave-count",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_staffs_early_leave_count(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let staffs_early_leave_count: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_staffs_early_leave_count(state.database.as_ref(), id, staffs_early_leave_count)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/staffs-required",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_staffs_required(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let staffs_required: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_staffs_required(state.database.as_ref(), id, staffs_required)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/availability",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_availability(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let availability: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_availability(state.database.as_ref(), id, availability)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/shift-type",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_shift_type(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let shift_type: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_shift_type(state.database.as_ref(), id, shift_type)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-shift/gender",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_shift_gender(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let gender: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch shifts").await?;
    let target = super::handle::get_list_shift(state.database.as_ref(), id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let service_user = state.database.id::<UserListUser>(target.user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::debug(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&target.user_id));
            (StatusCode::NOT_FOUND, format!("no user {}", target.user_id))
        })?;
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
    if user_list_user.company_id != service_user.company_id {
        span.record("status", 403).record("message", "only management may patch shifts");
        return Err((StatusCode::FORBIDDEN, "only management may patch shifts".to_string()));
    }
    super::handle::patch_list_shift_gender(state.database.as_ref(), id, gender)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
