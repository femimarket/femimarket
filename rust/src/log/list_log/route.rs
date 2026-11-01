use crate::commands::serve::AppState;
use crate::log::list_log::LogListLog;
use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-log",
            axum::routing::get(list_log)
                .post(post_list_log)
                .put(put_list_log),
        )
        .route(
            "/list-log/asset-id",
            axum::routing::patch(patch_list_log_asset_id),
        )
        .route(
            "/list-log/password",
            axum::routing::patch(patch_list_log_password),
        )
        .route(
            "/list-log/timestamp",
            axum::routing::patch(patch_list_log_timestamp),
        )
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "listed logs",
    ),
)]
pub(crate) async fn list_log(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut wanted: LogListLog = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            span.record("status", 400).record(
                "message",
                tracing::field::display(format_args!(
                    "{} got {}",
                    "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
                    filter.len()
                )),
            );
            return Err((
                StatusCode::BAD_REQUEST,
                "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
            ));
        }
        hex::decode_to_slice(filter.as_bytes(), unsafe {
            std::slice::from_raw_parts_mut(&mut wanted as *mut LogListLog as *mut u8, 64)
        })
        .map_err(|error| {
            span.record("status", 400)
                .record("message", tracing::field::display(&error));
            (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
        })?;
    }
    let ops: u64 = unsafe {
        std::ptr::read_unaligned((&wanted as *const LogListLog as *const u8).add(8) as *const u64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may list logs",
        )
        .await?;
    let mut found: [std::mem::MaybeUninit<LogListLog>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let count = super::handle::list_log(state.database.as_ref(), &wanted, ops, &mut found)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            found.as_ptr() as *const u8,
            count * std::mem::size_of::<LogListLog>(),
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
        static_message = "created a log",
    ),
)]
pub(crate) async fn post_list_log(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<LogListLog>();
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
            "only management may create logs",
        )
        .await?;
    let log_list_log = super::handle::post_list_log(state.database.as_ref(), unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const LogListLog)
    })
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", error);
        (StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &log_list_log as *const LogListLog as *const u8,
            std::mem::size_of::<LogListLog>(),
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
        static_message = "updated a log",
    ),
)]
pub(crate) async fn put_list_log(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<LogListLog>();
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
    let log_list_log: LogListLog =
        unsafe { std::ptr::read_unaligned(body.as_ptr() as *const LogListLog) };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update logs",
        )
        .await?;
    super::handle::put_list_log(state.database.as_ref(), log_list_log)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&log_list_log.id));
            (StatusCode::NOT_FOUND, "no log")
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
        static_message = "changed the asset id of a log",
    ),
)]
pub(crate) async fn patch_list_log_asset_id(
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
    let asset_id: u64 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch logs",
        )
        .await?;
    super::handle::patch_list_log_asset_id(state.database.as_ref(), id, asset_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no log")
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
        static_message = "changed the password of a log",
    ),
)]
pub(crate) async fn patch_list_log_password(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 32]>();
    if body.len() != expected_stride {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "{} got {}",
                "PAYLOAD_SIZE_MISMATCH: Expected exact 40 byte stride",
                body.len()
            )),
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 40 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let password: [u8; 32] = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 32])
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch logs",
        )
        .await?;
    super::handle::patch_list_log_password(state.database.as_ref(), id, password)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no log")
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
        static_message = "changed the timestamp of a log",
    ),
)]
pub(crate) async fn patch_list_log_timestamp(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<i64>();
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
    let timestamp: i64 = unsafe {
        std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const i64)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch logs",
        )
        .await?;
    super::handle::patch_list_log_timestamp(state.database.as_ref(), id, timestamp)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no log")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
