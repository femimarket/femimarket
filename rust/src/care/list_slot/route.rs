use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::commands::serve::AppState;
use crate::care::list_slot::CareListSlot;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-slot",
            axum::routing::get(list_slot).post(post_list_slot).put(put_list_slot),
        )
        .route("/list-slot/user-id", axum::routing::patch(patch_list_slot_user_id))
        .route("/list-slot/start-time", axum::routing::patch(patch_list_slot_start_time))
        .route("/list-slot/end-time", axum::routing::patch(patch_list_slot_end_time))
        .route(
            "/list-slot/duration-mins",
            axum::routing::patch(patch_list_slot_duration_mins),
        )
        .route(
            "/list-slot/earliest-start",
            axum::routing::patch(patch_list_slot_earliest_start),
        )
        .route(
            "/list-slot/latest-start",
            axum::routing::patch(patch_list_slot_latest_start),
        )
        .route(
            "/list-slot/ideal-start",
            axum::routing::patch(patch_list_slot_ideal_start),
        )
        .route(
            "/list-slot/permissioned-from",
            axum::routing::patch(patch_list_slot_permissioned_from),
        )
        .route(
            "/list-slot/permissioned-to",
            axum::routing::patch(patch_list_slot_permissioned_to),
        )
        .route("/list-slot/weight", axum::routing::patch(patch_list_slot_weight))
        .route(
            "/list-slot/max-late-mins",
            axum::routing::patch(patch_list_slot_max_late_mins),
        )
        .route(
            "/list-slot/max-early-leave-min",
            axum::routing::patch(patch_list_slot_max_early_leave_min),
        )
        .route(
            "/list-slot/staffs-early-leave-count",
            axum::routing::patch(patch_list_slot_staffs_early_leave_count),
        )
        .route(
            "/list-slot/staffs-required",
            axum::routing::patch(patch_list_slot_staffs_required),
        )
        .route(
            "/list-slot/availability",
            axum::routing::patch(patch_list_slot_availability),
        )
        .route("/list-slot/slot-type", axum::routing::patch(patch_list_slot_slot_type))
        .route("/list-slot/gender", axum::routing::patch(patch_list_slot_gender))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_slot(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut wanted: CareListSlot = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            span.record("status", 400)
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "{} got {}",
                            "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
                            filter.len()
                        ),
                    ),
                );
            return Err((
                StatusCode::BAD_REQUEST,
                "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
            ));
        }
        hex::decode_to_slice(
                filter.as_bytes(),
                unsafe {
                    std::slice::from_raw_parts_mut(
                        &mut wanted as *mut CareListSlot as *mut u8,
                        64,
                    )
                },
            )
            .map_err(|error| {
                span.record("status", 400)
                    .record("message", tracing::field::display(&error));
                (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
            })?;
    }
    let ops: u64 = unsafe {
        std::ptr::read_unaligned(
            (&wanted as *const CareListSlot as *const u8).add(8) as *const u64,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may list slots",
        )
        .await?;
    let mut found: [std::mem::MaybeUninit<CareListSlot>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = super::handle::list_slot(
            state.database.as_ref(),
            &wanted,
            ops,
            &mut found,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            found.as_ptr() as *const u8,
            count * std::mem::size_of::<CareListSlot>(),
        )
    };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn post_list_slot(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListSlot>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let care_list_slot: CareListSlot = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareListSlot)
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may create slots",
        )
        .await?;
    let slot = super::handle::post_list_slot(state.database.as_ref(), care_list_slot)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &slot as *const CareListSlot as *const u8,
            std::mem::size_of::<CareListSlot>(),
        )
    };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn put_list_slot(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListSlot>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let care_list_slot: CareListSlot = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareListSlot)
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update slots",
        )
        .await?;
    super::handle::put_list_slot(state.database.as_ref(), care_list_slot)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&care_list_slot.id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_user_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let user_id: u64 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_user_id(state.database.as_ref(), id, user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_start_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let start_time: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_start_time(state.database.as_ref(), id, start_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_end_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let end_time: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_end_time(state.database.as_ref(), id, end_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_duration_mins(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let duration_mins: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_duration_mins(
            state.database.as_ref(),
            id,
            duration_mins,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_earliest_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let earliest_start: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_earliest_start(
            state.database.as_ref(),
            id,
            earliest_start,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_latest_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let latest_start: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_latest_start(
            state.database.as_ref(),
            id,
            latest_start,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_ideal_start(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let ideal_start: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_ideal_start(state.database.as_ref(), id, ideal_start)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_permissioned_from(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let permissioned_from: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_permissioned_from(
            state.database.as_ref(),
            id,
            permissioned_from,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_permissioned_to(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u16>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 10 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let permissioned_to: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_permissioned_to(
            state.database.as_ref(),
            id,
            permissioned_to,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_weight(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let weight: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_weight(state.database.as_ref(), id, weight)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_max_late_mins(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let max_late_mins: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_max_late_mins(
            state.database.as_ref(),
            id,
            max_late_mins,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_max_early_leave_min(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let max_early_leave_min: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_max_early_leave_min(
            state.database.as_ref(),
            id,
            max_early_leave_min,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_staffs_early_leave_count(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let staffs_early_leave_count: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_staffs_early_leave_count(
            state.database.as_ref(),
            id,
            staffs_early_leave_count,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_staffs_required(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let staffs_required: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_staffs_required(
            state.database.as_ref(),
            id,
            staffs_required,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_availability(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let availability: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_availability(
            state.database.as_ref(),
            id,
            availability,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_slot_type(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let slot_type: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_slot_type(state.database.as_ref(), id, slot_type)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_slot_gender(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let gender: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch slots",
        )
        .await?;
    super::handle::patch_list_slot_gender(state.database.as_ref(), id, gender)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no slot")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
