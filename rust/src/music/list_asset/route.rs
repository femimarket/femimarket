use axum::body::Bytes;
use axum::extract::{Multipart, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use futures::TryStreamExt;
use tokio::io::AsyncReadExt;

use crate::commands::serve::AppState;
use crate::music::list_asset::MusicListAsset;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route("/list-asset", axum::routing::get(list_asset).post(post_list_asset).put(put_list_asset))
        .route("/list-asset/user-id", axum::routing::patch(patch_list_asset_user_id))
        .route("/list-asset/asset-type", axum::routing::patch(patch_list_asset_asset_type))
        .route("/list-asset/name", axum::routing::patch(patch_list_asset_name))
}

#[utoipa::path(
    get,
    path = "/list-asset",
    tag = "music",
    security(("bearer" = [])),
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
pub(crate) async fn list_asset(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    headers: HeaderMap,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let mut wanted: MusicListAsset = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        if filter.len() != 128 {
            let message = format!("FILTER_SIZE_MISMATCH: Expected exact 128 hex characters, got {}", filter.len());
            span.record("status", 400).record("message", tracing::field::display(&message));
            return Err((StatusCode::BAD_REQUEST, message));
        }
        hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut MusicListAsset as *mut u8, 64) }).map_err(|error| {
            let message = format!("filter: {error}");
            span.record("status", 400).record("message", tracing::field::display(&message));
            (StatusCode::BAD_REQUEST, message)
        })?;
    }
    let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const MusicListAsset as *const u8).add(8) as *const u64) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may list assets").await?;
    let assets = super::handle::list_asset(state.database.as_ref(), &wanted, ops)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(assets.as_ptr() as *const u8, assets.len() * std::mem::size_of::<MusicListAsset>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}

#[utoipa::path(
    post,
    path = "/list-asset",
    tag = "music",
    security(("bearer" = [])),
    request_body(content = Vec<u8>, content_type = "multipart/form-data"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        file = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn post_list_asset(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: Multipart,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may create assets").await?;
    let mut record: Option<MusicListAsset> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("record") {
            let body = field.bytes().await.map_err(|error| {
                span.record("status", 400).record("message", tracing::field::display(&error));
                (StatusCode::BAD_REQUEST, error.to_string())
            })?;
            let expected_stride = std::mem::size_of::<MusicListAsset>();
            if body.len() != expected_stride {
                let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
                span.record("status", 400).record("message", tracing::field::display(&message));
                return Err((StatusCode::BAD_REQUEST, message));
            }
            record = Some(unsafe { std::ptr::read_unaligned(body.as_ptr() as *const MusicListAsset) });
        } else if field.name() == Some("file") {
            let music_list_asset = record.ok_or_else(|| {
                span.record("status", 400).record("message", "the 'record' part must come before the 'file' part");
                (StatusCode::BAD_REQUEST, "the 'record' part must come before the 'file' part".to_string())
            })?;
            let name = field.file_name().ok_or_else(|| {
                span.record("status", 400).record("message", "the 'file' part has no filename");
                (StatusCode::BAD_REQUEST, "the 'file' part has no filename".to_string())
            })?.to_string();
            span.record("file", tracing::field::display(&name));
            let mut reader = tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other));
            let mut head = Vec::new();
            (&mut reader).take(8192).read_to_end(&mut head).await.map_err(|error| {
                span.record("status", 400).record("message", tracing::field::display(&error));
                (StatusCode::BAD_REQUEST, error.to_string())
            })?;
            let kind = infer::get(&head);
            let matches = match music_list_asset.asset_type {
                MusicListAsset::ASSET_TYPE_SONG => kind.map(|kind| kind.mime_type()) == Some("audio/mpeg"),
                MusicListAsset::ASSET_TYPE_INSTRUMENTAL => kind.map(|kind| kind.matcher_type()) == Some(infer::MatcherType::Audio),
                MusicListAsset::ASSET_TYPE_FRONT_COVER | MusicListAsset::ASSET_TYPE_PROTAGONIST | MusicListAsset::ASSET_TYPE_SCENE => kind.map(|kind| kind.matcher_type()) == Some(infer::MatcherType::Image),
                MusicListAsset::ASSET_TYPE_VIDEO => kind.map(|kind| kind.matcher_type()) == Some(infer::MatcherType::Video),
                _ => false,
            };
            if !matches {
                let message = format!("'{name}' does not match asset type {}", music_list_asset.asset_type);
                span.record("status", 400).record("message", tracing::field::display(&message));
                return Err((StatusCode::BAD_REQUEST, message));
            }
            let asset = super::handle::post_list_asset(state.database.as_ref(), &state.fs_url, music_list_asset, name.clone(), head.as_slice().chain(reader))
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", tracing::field::display(&error));
                    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
                })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(&asset as *const MusicListAsset as *const u8, std::mem::size_of::<MusicListAsset>()) };
            return Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())));
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form".to_string()))
}

#[utoipa::path(
    put,
    path = "/list-asset",
    tag = "music",
    security(("bearer" = [])),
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
pub(crate) async fn put_list_asset(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<MusicListAsset>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let music_list_asset: MusicListAsset = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const MusicListAsset) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may update assets").await?;
    super::handle::put_list_asset(state.database.as_ref(), music_list_asset)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&music_list_asset.id));
            (StatusCode::NOT_FOUND, format!("no asset {}", music_list_asset.id))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-asset/user-id",
    tag = "music",
    security(("bearer" = [])),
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
pub(crate) async fn patch_list_asset_user_id(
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
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch assets").await?;
    super::handle::patch_list_asset_user_id(state.database.as_ref(), id, user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no asset {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-asset/asset-type",
    tag = "music",
    security(("bearer" = [])),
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
pub(crate) async fn patch_list_asset_asset_type(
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
    let asset_type: u8 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch assets").await?;
    super::handle::patch_list_asset_asset_type(state.database.as_ref(), id, asset_type)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no asset {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

#[utoipa::path(
    patch,
    path = "/list-asset/name",
    tag = "music",
    security(("bearer" = [])),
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
pub(crate) async fn patch_list_asset_name(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 39]>();
    if body.len() != expected_stride {
        let message = format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len());
        span.record("status", 400).record("message", tracing::field::display(&message));
        return Err((StatusCode::BAD_REQUEST, message));
    }
    let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
    let name: [u8; 39] = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 39]) };
    crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may patch assets").await?;
    super::handle::patch_list_asset_name(state.database.as_ref(), id, name)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no asset {id}"))
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
