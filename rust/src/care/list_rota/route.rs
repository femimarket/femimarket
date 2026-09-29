use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::commands::serve::AppState;
use crate::care::list_rota::CareListRota;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-rota",
            axum::routing::get(list_rota).post(post_list_rota).put(put_list_rota),
        )
        .route("/list-rota/user-id", axum::routing::patch(patch_list_rota_user_id))
        .route("/list-rota/second3", axum::routing::patch(patch_list_rota_second3))
        .route(
            "/list-rota/day-from-280926",
            axum::routing::patch(patch_list_rota_day_from_280926),
        )
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut wanted: CareListRota = unsafe { std::mem::zeroed() };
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
                        &mut wanted as *mut CareListRota as *mut u8,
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
            (&wanted as *const CareListRota as *const u8).add(8) as *const u64,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may list rotas",
        )
        .await?;
    let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = super::handle::list_rota(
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
            count * std::mem::size_of::<CareListRota>(),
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
pub(crate) async fn post_list_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListRota>();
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
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may create rotas",
        )
        .await?;
    let care_list_rota = super::handle::post_list_rota(
            state.database.as_ref(),
            unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListRota) },
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &care_list_rota as *const CareListRota as *const u8,
            std::mem::size_of::<CareListRota>(),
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
pub(crate) async fn put_list_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<CareListRota>();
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
    let care_list_rota: CareListRota = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareListRota)
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update rotas",
        )
        .await?;
    super::handle::put_list_rota(state.database.as_ref(), care_list_rota)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&care_list_rota.id));
            (StatusCode::NOT_FOUND, "no rota")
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
pub(crate) async fn patch_list_rota_user_id(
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
            "only management may patch rotas",
        )
        .await?;
    super::handle::patch_list_rota_user_id(state.database.as_ref(), id, user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no rota")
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
pub(crate) async fn patch_list_rota_second3(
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
    let second3: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch rotas",
        )
        .await?;
    super::handle::patch_list_rota_second3(state.database.as_ref(), id, second3)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no rota")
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
pub(crate) async fn patch_list_rota_day_from_280926(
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
    let day_from_280926: u16 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u16,
        )
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch rotas",
        )
        .await?;
    super::handle::patch_list_rota_day_from_280926(
            state.database.as_ref(),
            id,
            day_from_280926,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no rota")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
