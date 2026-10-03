use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::db_service::DbService;
use crate::chat::list_post_filter::ChatListPostFilterDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-post-filter", axum::routing::post(list_post_filter))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn list_post_filter(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: axum::extract::Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
            "only management and staff may filter posts",
        )
        .await?;
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let chat_list_post_filter_dto = match sent {
                Some(chat_list_post_filter_dto) => chat_list_post_filter_dto,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'dto' field before the 'file' field");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "no 'dto' field before the 'file' field",
                    ));
                }
            };
            let text = field
                .bytes()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                })?;
            let answer = super::handle::list_post_filter(
                    state.database.as_ref(),
                    user_list_id.id,
                    user_list_id.user_type,
                    chat_list_post_filter_dto,
                    &text,
                )
                .await
                .map_err(|error| {
                    span.record("status", 422).record("message", error);
                    (StatusCode::UNPROCESSABLE_ENTITY, error)
                })?;
            span.record("status", 200);
            return Ok(axum::response::Response::new(axum::body::Body::from(answer)));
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
            if bytes.len() != std::mem::size_of::<ChatListPostFilterDto>() {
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
                std::ptr::read_unaligned(bytes.as_ptr() as *const ChatListPostFilterDto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
