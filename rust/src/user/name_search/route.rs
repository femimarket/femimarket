use crate::user::list_id::UserListId;
use crate::user::name_search::UserNameSearchDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/name-search", axum::routing::post(name_search))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn name_search(
    axum::extract::State(state): axum::extract::State<crate::commands::serve::AppState>,
    axum_extra::TypedHeader(
        axum_extra::headers::Authorization(bearer),
    ): axum_extra::TypedHeader<
        axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>,
    >,
    mut multipart: axum::extract::Multipart,
) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
    let span = tracing::Span::current();
    state
        .require(
            bearer.token(),
            &span,
            UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may search names",
        )
        .await?;
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let user_name_search_dto = match sent {
                Some(user_name_search_dto) => user_name_search_dto,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'dto' field before the 'file' field");
                    return Err((
                        axum::http::StatusCode::BAD_REQUEST,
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
                    (
                        axum::http::StatusCode::BAD_REQUEST,
                        "the 'file' part could not be read",
                    )
                })?;
            let answer = super::handle::name_search(
                    state.database.as_ref(),
                    &state.media_dir,
                    user_name_search_dto,
                    &text,
                )
                .await
                .map_err(|error| {
                    span.record("status", 422).record("message", error);
                    (axum::http::StatusCode::UNPROCESSABLE_ENTITY, error)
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
                    (
                        axum::http::StatusCode::BAD_REQUEST,
                        "the 'dto' part could not be read",
                    )
                })?;
            if bytes.len() != std::mem::size_of::<UserNameSearchDto>() {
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
                    axum::http::StatusCode::BAD_REQUEST,
                    "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
                ));
            }
            sent = Some(unsafe {
                std::ptr::read_unaligned(bytes.as_ptr() as *const UserNameSearchDto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((axum::http::StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
