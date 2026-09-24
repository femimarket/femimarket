use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use futures::TryStreamExt;
use tokio::io::AsyncReadExt;

use crate::music::assets::Asset;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/assets/create", axum::routing::post(create))
}

// schema-only: the OpenAPI object for the multipart form, never constructed at runtime
#[derive(utoipa::ToSchema)]
pub struct UploadAsset {
    #[schema(value_type = String, format = Binary)]
    #[allow(dead_code)]
    pub file: String,
}

#[utoipa::path(
    post,
    path = "/assets/create",
    tag = "assets",
    security(("bearer" = [])),
    request_body(content = UploadAsset, content_type = "multipart/form-data"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = UNAUTHORIZED, body = String), (status = BAD_REQUEST, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        token = tracing::field::Empty,
        file = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn create(
    State(state): State<AppState>,
    bearer: Option<TypedHeader<Authorization<Bearer>>>,
    mut multipart: Multipart,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let TypedHeader(Authorization(bearer)) = bearer.ok_or_else(|| {
        span.record("status", 401).record("message", "no bearer token on the request");
        (StatusCode::UNAUTHORIZED, "no bearer token on the request".to_string())
    })?;
    let user = crate::user::get_me::handle::get_me(state.database.user_list_user(), bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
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
            let kind = infer::get(&head).ok_or_else(|| {
                span.record("status", 400).record("message", tracing::field::display(format!("could not sniff the type of '{name}'")));
                (StatusCode::BAD_REQUEST, format!("could not sniff the type of '{name}'"))
            })?;
            if kind.matcher_type() != infer::MatcherType::Audio {
                span.record("status", 400).record("message", tracing::field::display(format!("'{name}' is {:?}, not a supported medium", kind.matcher_type())));
                return Err((StatusCode::BAD_REQUEST, format!("'{name}' is {:?}, not a supported medium", kind.matcher_type())));
            }
            let asset = super::handle::create(&state, user.id, name.clone(), head.as_slice().chain(reader))
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", tracing::field::display(&error));
                    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
                })?
                .ok_or_else(|| {
                    span.record("status", 400).record("message", tracing::field::display(format!("asset '{name}' already exists")));
                    (StatusCode::BAD_REQUEST, format!("asset '{name}' already exists"))
                })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(&asset as *const Asset as *const u8, std::mem::size_of::<Asset>()) };
            return Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())));
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form".to_string()))
}
