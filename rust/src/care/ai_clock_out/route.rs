use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::db_service::DbService;
use crate::care::ai_clock_out::CareAiClockOutDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/ai-clock-out", axum::routing::post(ai_clock_out))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn ai_clock_out(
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
    let care_ai_clock_out_dto: CareAiClockOutDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareAiClockOutDto)
    };
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF
                | crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only staff and management may clock out",
        )
        .await?;
    super::handle::ai_clock_out(
            state.database.as_ref(),
            &state.media_dir,
            &state.anthropic_url,
            &state.anthropic_api_key,
            &state.anthropic_model,
            user_list_id.id,
            care_ai_clock_out_dto,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
