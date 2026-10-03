use crate::db_service::DbService;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::commands::serve::AppState;
use crate::ui::list_screen::UiListScreen;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-screen",
            axum::routing::get(list_screen).post(post_list_screen).put(put_list_screen),
        )
        .route("/list-screen/asset-id", axum::routing::patch(patch_list_screen_asset_id))
        .route("/list-screen/name", axum::routing::patch(patch_list_screen_name))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_screen(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    use axum_extra::headers::HeaderMapExt;
    let span = tracing::Span::current();
    let bearer = headers.typed_get::<Authorization<Bearer>>();
    let mut wanted: UiListScreen = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            span.record("status", 400)
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters got {}",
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
                        &mut wanted as *mut UiListScreen as *mut u8,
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
            (&wanted as *const UiListScreen as *const u8).add(8) as *const u64,
        )
    };
    let logged_in = match bearer {
        Some(Authorization(bearer)) => {
            state
                .require(
                    bearer.token(),
                    &span,
                    crate::user::list_id::UserListId::MASK_USER_TYPE_SERVICE_USER
                        | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF
                        | crate::user::list_id::UserListId::MASK_USER_TYPE_CANDIDATE
                        | crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                        | crate::user::list_id::UserListId::MASK_USER_TYPE_COMPANY,
                    "only a user may list screens",
                )
                .await?;
            true
        }
        None => false,
    };
    let mut found: [std::mem::MaybeUninit<UiListScreen>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = super::handle::list_screen(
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
    let mut kept = count;
    if !logged_in {
        let mut found_public: [std::mem::MaybeUninit<
            crate::graph::list_link::GraphListLink,
        >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        let public = state
            .database
            .filter1000(
                crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                |link: &crate::graph::list_link::GraphListLink| {
                    link.link_type
                        == crate::graph::list_link::GraphListLink::LINK_TYPE_UI_LIST_SCREEN_PUBLIC
                },
                &mut found_public,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
        let links = unsafe {
            std::slice::from_raw_parts(
                found_public.as_ptr() as *const crate::graph::list_link::GraphListLink,
                public,
            )
        };
        kept = 0;
        for position in 0..count {
            let screen = unsafe { found[position].assume_init() };
            if links.iter().any(|link| link.a_id == screen.id) {
                found[kept] = std::mem::MaybeUninit::new(screen);
                kept += 1;
            }
        }
        if kept == 0 {
            span.record("status", 401)
                .record("message", "no public screen matches, and no bearer was sent");
            return Err((
                StatusCode::UNAUTHORIZED,
                "only a public screen may be listed without a login",
            ));
        }
    }
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            found.as_ptr() as *const u8,
            kept * std::mem::size_of::<UiListScreen>(),
        )
    };
    Ok(
        axum::response::Response::new(
            axum::body::Body::from(Bytes::copy_from_slice(bytes)),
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
pub(crate) async fn post_list_screen(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<UiListScreen>();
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
            "only management may create screens",
        )
        .await?;
    let ui_list_screen = super::handle::post_list_screen(
            state.database.as_ref(),
            unsafe { std::ptr::read_unaligned(body.as_ptr() as *const UiListScreen) },
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &ui_list_screen as *const UiListScreen as *const u8,
            std::mem::size_of::<UiListScreen>(),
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
pub(crate) async fn put_list_screen(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<UiListScreen>();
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
    let ui_list_screen: UiListScreen = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const UiListScreen)
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may update screens",
        )
        .await?;
    super::handle::put_list_screen(state.database.as_ref(), ui_list_screen)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404)
                .record("message", tracing::field::display(&ui_list_screen.id));
            (StatusCode::NOT_FOUND, "no screen")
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
pub(crate) async fn patch_list_screen_asset_id(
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
            "only management may patch screens",
        )
        .await?;
    super::handle::patch_list_screen_asset_id(state.database.as_ref(), id, asset_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no screen")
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
pub(crate) async fn patch_list_screen_name(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 40]>();
    if body.len() != expected_stride {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "{} got {}",
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 48 byte stride", body
                        .len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 48 byte stride",
        ));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let name: [u8; 40] = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 40],
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch screens",
        )
        .await?;
    super::handle::patch_list_screen_name(state.database.as_ref(), id, name)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no screen")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
