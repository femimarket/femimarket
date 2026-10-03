use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::commands::serve::AppState;
use crate::user::list_id::UserListId;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-id",
            axum::routing::get(list_id).post(post_list_id).put(put_list_id),
        )
        .route("/list-id/user-type", axum::routing::patch(patch_list_id_user_type))
        .route("/list-id/password", axum::routing::patch(patch_list_id_password))
        .route("/list-id/asset-id", axum::routing::patch(patch_list_id_asset_id))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_id(
    axum::extract::State(state): axum::extract::State<crate::commands::serve::AppState>,
    axum_extra::TypedHeader(
        axum_extra::headers::Authorization(bearer),
    ): axum_extra::TypedHeader<
        axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>,
    >,
    headers: axum::http::HeaderMap,
) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut wanted: UserListId = unsafe { std::mem::zeroed() };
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
                axum::http::StatusCode::BAD_REQUEST,
                "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
            ));
        }
        hex::decode_to_slice(
                filter.as_bytes(),
                unsafe {
                    std::slice::from_raw_parts_mut(
                        &mut wanted as *mut UserListId as *mut u8,
                        std::mem::size_of::<UserListId>(),
                    )
                },
            )
            .map_err(|error| {
                span.record("status", 400)
                    .record("message", tracing::field::display(&error));
                (axum::http::StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
            })?;
    }
    let ops: u64 = unsafe {
        std::ptr::read_unaligned(
            (&wanted as *const UserListId as *const u8).add(8) as *const u64,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_STAFF,
            "only management and staff may list ids",
        )
        .await?;
    let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = super::handle::list_id(state.database.as_ref(), &wanted, ops, &mut found)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    Ok(
        axum::response::Response::new(
            axum::body::Body::from(
                unsafe {
                    std::slice::from_raw_parts(
                        found.as_ptr() as *const u8,
                        count * std::mem::size_of::<UserListId>(),
                    )
                }
                    .to_vec(),
            ),
        ),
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
pub(crate) async fn post_list_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<UserListId>();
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
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may create ids",
        )
        .await?;
    let user_list_id = super::handle::post_list_id(
            state.database.as_ref(),
            unsafe { std::ptr::read_unaligned(body.as_ptr() as *const UserListId) },
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &user_list_id as *const UserListId as *const u8,
            std::mem::size_of::<UserListId>(),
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
pub(crate) async fn put_list_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<UserListId>();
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
    let user_list_id: UserListId = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const UserListId)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update ids",
        )
        .await?;
    super::handle::put_list_id(state.database.as_ref(), user_list_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&user_list_id.id));
            (StatusCode::NOT_FOUND, "no id")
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
pub(crate) async fn patch_list_id_user_type(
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
    let user_type: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch ids",
        )
        .await?;
    super::handle::patch_list_id_user_type(state.database.as_ref(), id, user_type)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no id")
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
pub(crate) async fn patch_list_id_password(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 32]>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 40 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 40 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let password: [u8; 32] = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 32],
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch ids",
        )
        .await?;
    super::handle::patch_list_id_password(state.database.as_ref(), id, password)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no id")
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
pub(crate) async fn patch_list_id_asset_id(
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
    let asset_id: u64 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch ids",
        )
        .await?;
    super::handle::patch_list_id_asset_id(state.database.as_ref(), id, asset_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no id")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
