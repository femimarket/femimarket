use crate::user::list_id::UserListId;
use crate::user::get_name1000::UserGetName1000Dto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-name1000", axum::routing::post(get_name1000))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn get_name1000(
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
            UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_STAFF,
            "only management and staff may read names",
        )
        .await?;
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let user_get_name1000_dto = match sent {
                Some(user_get_name1000_dto) => user_get_name1000_dto,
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
            let names = super::handle::get_name1000(
                    state.database.as_ref(),
                    &state.media_dir,
                    user_get_name1000_dto,
                    &text,
                )
                .await
                .map_err(|error| {
                    span.record("status", 422).record("message", error);
                    (axum::http::StatusCode::UNPROCESSABLE_ENTITY, error)
                })?;
            span.record("status", 200);
            let mut response = axum::response::Response::new(
                axum::body::Body::from(names),
            );
            response
                .headers_mut()
                .insert(
                    axum::http::header::CONTENT_TYPE,
                    axum::http::HeaderValue::from_static("text/plain; charset=utf-8"),
                );
            return Ok(response);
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
            if bytes.len() != std::mem::size_of::<UserGetName1000Dto>() {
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
                std::ptr::read_unaligned(bytes.as_ptr() as *const UserGetName1000Dto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((axum::http::StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
