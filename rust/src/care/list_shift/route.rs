use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::care::list_rota_shift::CareListRotaShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route("/list-rota-shift", axum::routing::get(list_rota_shift).post(post_list_rota_shift).put(put_list_rota_shift))
        .route("/list-rota-shift/rota-id", axum::routing::patch(patch_list_rota_shift_rota_id))
        .route("/list-rota-shift/staff-id", axum::routing::patch(patch_list_rota_shift_staff_id))
        .route("/list-rota-shift/shift-id", axum::routing::patch(patch_list_rota_shift_shift_id))
        .route("/list-rota-shift/start-time", axum::routing::patch(patch_list_rota_shift_start_time))
        .route("/list-rota-shift/end-time", axum::routing::patch(patch_list_rota_shift_end_time))
        .route("/list-rota-shift/status", axum::routing::patch(patch_list_rota_shift_status))
}

#[utoipa::path(
    get,
    path = "/list-rota-shift",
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
pub(crate) async fn list_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let mut wanted: CareListRotaShift = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            let message = format!("FILTER_SIZE_MISMATCH: Expected exact 128 hex characters, got {}", filter.len());
            span.record("status", 400).record("message", tracing::field::display(&message));
            return Err((StatusCode::BAD_REQUEST, message));
        }
        hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut CareListRotaShift as *mut u8, 64) }).map_err(|error| {
            let message = format!("filter: {error}");
            span.record("status", 400).record("message", tracing::field::display(&message));
            (StatusCode::BAD_REQUEST, message)
        })?;
    }
    let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const CareListRotaShift as *const u8).add(8) as *const u64) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may read the rota shifts").await?;
    let rota_shifts = super::handle::list_rota_shift(state.database.as_ref(), &wanted, ops)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * std::mem::size_of::<CareListRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}

#[utoipa::path(
    post,
    path = "/list-rota-shift",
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
pub(crate) async fn post_list_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListRotaShift>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_list_rota_shift: CareListRotaShift = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListRotaShift) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may create rota shifts").await?;
    let rota_shift = super::handle::post_list_rota_shift(state.database.as_ref(), care_list_rota_shift)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&rota_shift as *const CareListRotaShift as *const u8, std::mem::size_of::<CareListRotaShift>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}

#[utoipa::path(
    put,
    path = "/list-rota-shift",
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
pub(crate) async fn put_list_rota_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListRotaShift>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let care_list_rota_shift: CareListRotaShift = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListRotaShift) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may update rota shifts").await?;
    super::handle::put_list_rota_shift(state.database.as_ref(), care_list_rota_shift)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&care_list_rota_shift.id));
            (StatusCode::NOT_FOUND, format!("no rota shift {}", care_list_rota_shift.id))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/rota-id",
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
pub(crate) async fn patch_list_rota_shift_rota_id(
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
    let rota_id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_rota_id(state.database.as_ref(), id, rota_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/staff-id",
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
pub(crate) async fn patch_list_rota_shift_staff_id(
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
    let staff_id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_staff_id(state.database.as_ref(), id, staff_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/shift-id",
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
pub(crate) async fn patch_list_rota_shift_shift_id(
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
    let shift_id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_shift_id(state.database.as_ref(), id, shift_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/start-time",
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
pub(crate) async fn patch_list_rota_shift_start_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let start_time: u32 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_start_time(state.database.as_ref(), id, start_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/end-time",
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
pub(crate) async fn patch_list_rota_shift_end_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let end_time: u32 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_end_time(state.database.as_ref(), id, end_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-rota-shift/status",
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
pub(crate) async fn patch_list_rota_shift_status(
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
    let status: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch rota shifts").await?;
    super::handle::patch_list_rota_shift_status(state.database.as_ref(), id, status)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no rota shift {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
