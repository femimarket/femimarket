use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use crate::music::extract_asset::MusicExtractAssetDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/extract-asset", axum::routing::post(extract_asset))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn extract_asset(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    if body.len() != 64 {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
                        body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let music_extract_asset_dto: MusicExtractAssetDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const MusicExtractAssetDto)
    };
    crate::user::middleware::require(
            state.database.as_ref(),
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may extract assets",
        )
        .await?;
    let extracted = super::handle::extract_asset(
            state.database.as_ref(),
            &state.media_dir,
            music_extract_asset_dto,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    let content_type = match music_extract_asset_dto.extract_type {
        MusicExtractAssetDto::EXTRACT_TYPE_IMAGE => {
            match infer::get(&extracted) {
                Some(kind) => kind.mime_type(),
                None => {
                    span.record("status", 500)
                        .record("message", "cover picture type inference failed");
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "cover picture type inference failed",
                    ));
                }
            }
        }
        _ => "text/plain; charset=utf-8",
    };
    span.record("status", 200);
    let mut response = axum::response::Response::new(axum::body::Body::from(extracted));
    response
        .headers_mut()
        .insert(
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static(content_type),
        );
    Ok(response)
}
