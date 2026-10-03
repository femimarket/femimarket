use axum::extract::State;
use axum::http::StatusCode;
use crate::ui::hcl_to_ast::UiHclToAstDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/hcl-to-ast", axum::routing::post(hcl_to_ast))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn hcl_to_ast(
    State(state): State<AppState>,
    mut multipart: axum::extract::Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let ui_hcl_to_ast_dto = match sent {
                Some(ui_hcl_to_ast_dto) => ui_hcl_to_ast_dto,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'dto' field before the 'file' field");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "no 'dto' field before the 'file' field",
                    ));
                }
            };
            let source = field
                .bytes()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                })?;
            let answer = super::handle::hcl_to_ast(ui_hcl_to_ast_dto, &source)
                .map_err(|error| {
                    span.record("status", 400).record("message", error);
                    (StatusCode::BAD_REQUEST, error)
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
            if bytes.len() != std::mem::size_of::<UiHclToAstDto>() {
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
                std::ptr::read_unaligned(bytes.as_ptr() as *const UiHclToAstDto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
