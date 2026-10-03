use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::db_service::DbService;
use crate::chat::reply::ChatReplyDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/reply", axum::routing::post(reply))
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
pub(crate) async fn reply(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: axum::extract::Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    use futures::TryStreamExt;
    let span = tracing::Span::current();
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
            "only management and staff may write in a chat",
        )
        .await?;
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let chat_reply_dto = match sent {
                Some(chat_reply_dto) => chat_reply_dto,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'dto' field before the 'file' field");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "no 'dto' field before the 'file' field",
                    ));
                }
            };
            let comment = super::handle::reply(
                    state.database.as_ref(),
                    &state.media_dir,
                    user_list_id.id,
                    user_list_id.user_type,
                    chat_reply_dto,
                    tokio_util::io::StreamReader::new(
                        field.map_err(std::io::Error::other),
                    ),
                )
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            span.record("status", 200);
            return Ok(axum::response::Response::new(axum::body::Body::from(comment)));
        }
        if field.name() == Some("dto") {
            let bytes = field
                .bytes()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                })?;
            if bytes.len() != std::mem::size_of::<ChatReplyDto>() {
                span.record("status", 400)
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!(
                                "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
                                bytes.len()
                            ),
                        ),
                    );
                return Err((
                    StatusCode::BAD_REQUEST,
                    "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
                ));
            }
            sent = Some(unsafe {
                std::ptr::read_unaligned(bytes.as_ptr() as *const ChatReplyDto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
