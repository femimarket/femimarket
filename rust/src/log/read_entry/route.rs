use crate::commands::serve::AppState;
use crate::log::read_entry::LogReadEntryDto;
use axum::Router;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/read-entry", axum::routing::post(read_entry))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
        static_message = "read a log",
    ),
)]
pub(crate) async fn read_entry(
    axum::extract::State(state): axum::extract::State<crate::commands::serve::AppState>,
    axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<
        axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>,
    >,
    body: axum::body::Bytes,
) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
    let span = tracing::Span::current();
    if body.len() != 64 {
        span.record("status", 400).record(
            "message",
            tracing::field::display(format_args!(
                "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
                body.len()
            )),
        );
        return Err((
            axum::http::StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let log_read_entry_dto: LogReadEntryDto =
        unsafe { std::ptr::read_unaligned(body.as_ptr() as *const LogReadEntryDto) };
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may read logs",
        )
        .await?;
    let entries = super::handle::read_entry(
        state.database.as_ref(),
        &state.media_dir,
        log_read_entry_dto,
    )
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", error);
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::from(
        entries,
    )))
}
