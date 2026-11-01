use crate::commands::serve::AppState;
use crate::rota::generate::RotaGenerateDto;
use axum::Router;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/generate", axum::routing::post(generate))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn generate(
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
    let rota_generate_dto: RotaGenerateDto =
        unsafe { std::ptr::read_unaligned(body.as_ptr() as *const RotaGenerateDto) };
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may generate a rota",
        )
        .await?;
    let rota_model = match std::str::from_utf8(&state.rota_model) {
        Ok(rota_model) => rota_model.trim_end_matches('\0'),
        Err(_) => {
            span.record("status", 500)
                .record("message", "ROTA_MODEL is not utf-8");
            return Err((
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                "ROTA_MODEL is not utf-8",
            ));
        }
    };
    super::handle::generate(
        state.database.as_ref(),
        &state.media_dir,
        rota_model,
        user_list_id.id,
        user_list_id.user_type,
        rota_generate_dto,
    )
    .await
    .map_err(|error| {
        span.record("status", 500).record("message", error);
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
    })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}
