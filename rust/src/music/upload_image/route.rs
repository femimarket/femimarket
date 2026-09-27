use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use futures::TryStreamExt;
use tokio::io::AsyncReadExt;

use crate::commands::serve::AppState;
use crate::music::list_asset::MusicListAsset;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/upload-image", axum::routing::post(upload_image))
}

#[utoipa::path(
    post,
    path = "/upload-image",
    tag = "music",
    security(("bearer" = [])),
    request_body(content = super::MusicUploadImage, content_type = "multipart/form-data"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String), (status = BAD_REQUEST, body = String)),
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
pub(crate) async fn upload_image(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may upload images").await?;

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let name = field.file_name().ok_or_else(|| {
                span.record("status", 400).record("message", "the 'file' part has no filename");
                (StatusCode::BAD_REQUEST, "the 'file' part has no filename")
            })?.to_string();
            span.record("file", tracing::field::display(&name));
            let mut reader = tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other));
            let mut head = Vec::new();
            (&mut reader).take(8192).read_to_end(&mut head).await.map_err(|error| {
                span.record("status", 400).record("message", tracing::field::display(&error));
                (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
            })?;
            if infer::get(&head).map(|kind| kind.matcher_type()) != Some(infer::MatcherType::Image) {
                span.record("status", 400).record("message", tracing::field::display(format_args!("'{name}' is not an image")));
                return Err((StatusCode::BAD_REQUEST, "the file is not an image"));
            }
            let asset = super::handle::upload_image(&state, user.id, name.clone(), head.as_slice().chain(reader))
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", tracing::field::display(&error));
                    (StatusCode::INTERNAL_SERVER_ERROR, "the image could not be saved")
                })?
                .ok_or_else(|| {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("asset '{name}' already exists")));
                    (StatusCode::BAD_REQUEST, "asset name already exists")
                })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(&asset as *const MusicListAsset as *const u8, std::mem::size_of::<MusicListAsset>()) };
            return Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())));
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
