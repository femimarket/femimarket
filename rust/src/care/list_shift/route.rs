use crate::care::list_shift::CareListShift;
use crate::commands::serve::AppState;
use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-shift",
            axum::routing::get(list_shift)
                .post(post_list_shift)
                .put(put_list_shift),
        )
        .route(
            "/list-shift/rota-id",
            axum::routing::patch(patch_list_shift_rota_id),
        )
        .route(
            "/list-shift/staff-id",
            axum::routing::patch(patch_list_shift_staff_id),
        )
        .route(
            "/list-shift/slot-id",
            axum::routing::patch(patch_list_shift_slot_id),
        )
        .route(
            "/list-shift/start-time",
            axum::routing::patch(patch_list_shift_start_time),
        )
        .route(
            "/list-shift/end-time",
            axum::routing::patch(patch_list_shift_end_time),
        )
        .route(
            "/list-shift/status",
            axum::routing::patch(patch_list_shift_status),
        )
        .route(
            "/list-shift/clock-in",
            axum::routing::patch(patch_list_shift_clock_in),
        )
        .route(
            "/list-shift/clock-out",
            axum::routing::patch(patch_list_shift_clock_out),
        )
        .route(
            "/list-shift/rating",
            axum::routing::patch(patch_list_shift_rating),
        )
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "listed shifts",
    ),
)]
pub(crate) async fn list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: axum::http::HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut wanted: CareListShift = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        hex::decode_to_slice(filter.as_bytes(), unsafe {
            std::slice::from_raw_parts_mut(
                &mut wanted as *mut CareListShift as *mut u8,
                std::mem::size_of::<CareListShift>(),
            )
        })
        .map_err(|error| {
            span.record("status", 400)
                .record("message", tracing::field::display(&error));
            (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
        })?;
    }
    let ops: u64 = unsafe {
        std::ptr::read_unaligned((&wanted as *const CareListShift as *const u8).add(8) as *const u64)
    };
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
            "only management and staff may list shifts",
        )
        .await?;
    let mut found: [std::mem::MaybeUninit<CareListShift>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let count = super::handle::list_shift(
        state.database.as_ref(),
        user_list_id.id,
        user_list_id.user_type,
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
    Ok(axum::response::Response::new(axum::body::Body::from(
        unsafe {
            std::slice::from_raw_parts(
                found.as_ptr() as *const u8,
                count * std::mem::size_of::<CareListShift>(),
            )
        }
        .to_vec(),
    )))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "created a shift",
    ),
)]
pub(crate) async fn post_list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListShift>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may create shifts",
        )
        .await?;
    let care_list_shift = super::handle::post_list_shift(state.database.as_ref(), unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareListShift)
    })
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", error);
        (StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &care_list_shift as *const CareListShift as *const u8,
            std::mem::size_of::<CareListShift>(),
        )
    };
    Ok(axum::response::Response::new(axum::body::Body::from(
        bytes.to_vec(),
    )))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "updated a shift",
    ),
)]
pub(crate) async fn put_list_shift(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListShift>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let care_list_shift: CareListShift =
        unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListShift) };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update shifts",
        )
        .await?;
    super::handle::put_list_shift(state.database.as_ref(), care_list_shift)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&care_list_shift.id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the rota id of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_rota_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let rota_id: u64 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_rota_id(state.database.as_ref(), id, rota_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the staff id of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_staff_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let staff_id: u64 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_staff_id(state.database.as_ref(), id, staff_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the slot id of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_slot_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let slot_id: u64 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_slot_id(state.database.as_ref(), id, slot_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the start time of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_start_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let start_time: u32 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_start_time(state.database.as_ref(), id, start_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the end time of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_end_time(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let end_time: u32 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_end_time(state.database.as_ref(), id, end_time)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the status of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_status(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let status: u8 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_status(state.database.as_ref(), id, status)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the clock in of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_clock_in(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let clock_in: u32 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_clock_in(state.database.as_ref(), id, clock_in)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the clock out of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_clock_out(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u32>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 12 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let clock_out: u32 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u32)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_clock_out(state.database.as_ref(), id, clock_out)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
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
        static_message = "changed the rating of a shift",
    ),
)]
pub(crate) async fn patch_list_shift_rating(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let rating: u8 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch shifts",
        )
        .await?;
    super::handle::patch_list_shift_rating(state.database.as_ref(), id, rating)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no shift")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
