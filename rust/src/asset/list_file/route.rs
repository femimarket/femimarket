use crate::db_service::DbService;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
use axum::extract::Multipart;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::commands::serve::AppState;
use crate::asset::list_file::AssetListFile;
pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .route(
            "/list-file",
            axum::routing::get(list_file).post(post_list_file).put(put_list_file),
        )
        .route("/list-file/user-id", axum::routing::patch(patch_list_file_user_id))
        .route("/list-file/asset-type", axum::routing::patch(patch_list_file_asset_type))
        .route("/list-file/mime", axum::routing::patch(patch_list_file_mime))
        .route("/list-file/permission", axum::routing::patch(patch_list_file_permission))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_file(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    use axum_extra::headers::HeaderMapExt;
    let span = tracing::Span::current();
    let bearer = headers.typed_get::<Authorization<Bearer>>();
    let mut wanted: AssetListFile = unsafe { std::mem::zeroed() };
    if let Some(filter) = headers.get("filter") {
        hex::decode_to_slice(
                filter.as_bytes(),
                unsafe {
                    std::slice::from_raw_parts_mut(
                        &mut wanted as *mut AssetListFile as *mut u8,
                        std::mem::size_of::<AssetListFile>(),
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
            (&wanted as *const AssetListFile as *const u8).add(8) as *const u64,
        )
    };
    let mut found: [std::mem::MaybeUninit<AssetListFile>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = match bearer {
        Some(Authorization(bearer)) => {
            let user_list_id = state
                .require(
                    bearer.token(),
                    &span,
                    crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                        | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
                    "only management and staff may list files",
                )
                .await?;
            super::handle::list_file(
                    state.database.as_ref(),
                    user_list_id.id,
                    user_list_id.user_type,
                    &wanted,
                    ops,
                    &mut found,
                )
                .await
        }
        None => {
            state
                .database
                .filter1000(
                    KIND_ASSET_LIST_FILE,
                    |file: &AssetListFile| {
                        file.permission == AssetListFile::PERMISSION_PUBLIC
                            && file.passes_filter(&wanted, ops)
                    },
                    &mut found,
                )
                .await
        }
    }
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    Ok(
        axum::response::Response::new(
            axum::body::Body::from(
                unsafe {
                    std::slice::from_raw_parts(
                        found.as_ptr() as *const u8,
                        count * std::mem::size_of::<AssetListFile>(),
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
        file = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn post_list_file(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    use futures::TryStreamExt;
    use tokio::io::AsyncReadExt;
    let span = tracing::Span::current();
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF
                | crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only staff and management may create files",
        )
        .await?;
    let mut sent_password = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let mut reader = tokio_util::io::StreamReader::new(
                field.map_err(std::io::Error::other),
            );
            let mut head = Vec::new();
            (&mut reader)
                .take(8192)
                .read_to_end(&mut head)
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                })?;
            let (asset_type, mime) = match infer::get(&head).map(|kind| kind.mime_type())
            {
                Some("audio/mpeg") => {
                    (AssetListFile::ASSET_TYPE_AUDIO, AssetListFile::MIME_AUDIO_MP3)
                }
                Some("image/png") => {
                    (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_PNG)
                }
                Some("image/jpeg") => {
                    (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_JPG)
                }
                Some("application/pdf") => {
                    (
                        AssetListFile::ASSET_TYPE_APPLICATION,
                        AssetListFile::MIME_APPLICATION_PDF,
                    )
                }
                Some("text/html") => {
                    (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_HTML)
                }
                None if std::str::from_utf8(&head)
                    .err()
                    .is_none_or(|error| error.error_len().is_none()) => {
                    (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN)
                }
                _ => {
                    span.record("status", 400)
                        .record("message", "the file is not mp3, png, jpg, pdf or text");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "the file is not mp3, png, jpg, pdf or text",
                    ));
                }
            };
            let mut asset = super::handle::post_list_file(
                    state.database.as_ref(),
                    &state.media_dir,
                    user_list_id.id,
                    asset_type,
                    mime,
                    head.as_slice().chain(reader),
                )
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            if let Some(password) = sent_password {
                let mut password_path = [0u8; 1024];
                let mut unwritten = &mut password_path[..];
                std::io::Write::write_fmt(
                        &mut unwritten,
                        format_args!("{}/{}-password.txt", state.media_dir, asset.id),
                    )
                    .map_err(|_| (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the password file path is longer than 1,024 bytes",
                    ))?;
                let written = 1024 - unwritten.len();
                let password_file = std::str::from_utf8(&password_path[..written])
                    .map_err(|_| (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the password file path is not utf-8",
                    ))?;
                tokio::fs::write(password_file, &password)
                    .await
                    .map_err(|error| {
                        span.record("status", 500)
                            .record("message", tracing::field::display(&error));
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "the password file could not be written",
                        )
                    })?;
                asset.permission = AssetListFile::PERMISSION_PASSWORD;
                state
                    .database
                    .update_with_id(
                        asset.id,
                        unsafe {
                            std::slice::from_raw_parts(
                                &asset as *const AssetListFile as *const u8,
                                64,
                            )
                        },
                    )
                    .await
                    .map_err(|error| {
                        span.record("status", 500).record("message", error);
                        (StatusCode::INTERNAL_SERVER_ERROR, error)
                    })?;
            }
            span.record("status", 200);
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    &asset as *const AssetListFile as *const u8,
                    64,
                )
            };
            return Ok(
                axum::response::Response::new(axum::body::Body::from(bytes.to_vec())),
            );
        }
        if field.name() == Some("password") {
            let password = field
                .bytes()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'password' part could not be read")
                })?;
            if password.is_empty() || password.len() > 256 {
                span.record("status", 400)
                    .record("message", "the password is not 1 to 256 bytes");
                return Err((
                    StatusCode::BAD_REQUEST,
                    "the password is not 1 to 256 bytes",
                ));
            }
            sent_password = Some(password);
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        file = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn put_list_file(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    use futures::TryStreamExt;
    use tokio::io::AsyncReadExt;
    let span = tracing::Span::current();
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF
                | crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only staff and management may change files",
        )
        .await?;
    let mut sent_id = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let id = match sent_id {
                Some(id) => id,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'id' field before the 'file' field");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "no 'id' field before the 'file' field",
                    ));
                }
            };
            let mut reader = tokio_util::io::StreamReader::new(
                field.map_err(std::io::Error::other),
            );
            let mut head = Vec::new();
            (&mut reader)
                .take(8192)
                .read_to_end(&mut head)
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                })?;
            let (asset_type, mime) = match infer::get(&head).map(|kind| kind.mime_type())
            {
                Some("audio/mpeg") => {
                    (AssetListFile::ASSET_TYPE_AUDIO, AssetListFile::MIME_AUDIO_MP3)
                }
                Some("image/png") => {
                    (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_PNG)
                }
                Some("image/jpeg") => {
                    (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_JPG)
                }
                Some("application/pdf") => {
                    (
                        AssetListFile::ASSET_TYPE_APPLICATION,
                        AssetListFile::MIME_APPLICATION_PDF,
                    )
                }
                Some("text/html") => {
                    (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_HTML)
                }
                None if std::str::from_utf8(&head)
                    .err()
                    .is_none_or(|error| error.error_len().is_none()) => {
                    (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN)
                }
                _ => {
                    span.record("status", 400)
                        .record("message", "the file is not mp3, png, jpg, pdf or text");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "the file is not mp3, png, jpg, pdf or text",
                    ));
                }
            };
            super::handle::put_list_file(
                    state.database.as_ref(),
                    &state.media_dir,
                    user_list_id.id,
                    id,
                    asset_type,
                    mime,
                    head.as_slice().chain(reader),
                )
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            span.record("status", 200);
            return Ok(axum::response::Response::new(axum::body::Body::empty()));
        }
        if field.name() == Some("id") {
            let text = field
                .text()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'id' part could not be read")
                })?;
            sent_id = Some(
                text
                    .parse::<u64>()
                    .map_err(|error| {
                        span.record("status", 400)
                            .record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'id' part is not a number")
                    })?,
            );
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn patch_list_file_user_id(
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
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch files",
        )
        .await?;
    super::handle::patch_list_file_user_id(state.database.as_ref(), id, user_id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no file")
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
pub(crate) async fn patch_list_file_asset_type(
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
    let asset_type: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch files",
        )
        .await?;
    super::handle::patch_list_file_asset_type(state.database.as_ref(), id, asset_type)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no file")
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
pub(crate) async fn patch_list_file_mime(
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
    let mime: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch files",
        )
        .await?;
    super::handle::patch_list_file_mime(state.database.as_ref(), id, mime)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no file")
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
pub(crate) async fn patch_list_file_permission(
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
    let permission: u8 = unsafe {
        std::ptr::read_unaligned(
            body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
        )
    };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may patch files",
        )
        .await?;
    super::handle::patch_list_file_permission(state.database.as_ref(), id, permission)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, "no file")
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
