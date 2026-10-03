use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::ui::ast_to_hcl::UiAstToHclDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/ast-to-hcl", axum::routing::post(ast_to_hcl))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn ast_to_hcl(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    mut multipart: axum::extract::Multipart,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_SERVICE_USER
                | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF
                | crate::user::list_id::UserListId::MASK_USER_TYPE_CANDIDATE
                | crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
                | crate::user::list_id::UserListId::MASK_USER_TYPE_COMPANY,
            "only a logged-in user may write a screen's output",
        )
        .await?;
    let mut sent = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            let ui_ast_to_hcl_dto = match sent {
                Some(ui_ast_to_hcl_dto) => ui_ast_to_hcl_dto,
                None => {
                    span.record("status", 400)
                        .record("message", "no 'dto' field before the 'file' field");
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "no 'dto' field before the 'file' field",
                    ));
                }
            };
            let tree = field
                .bytes()
                .await
                .map_err(|error| {
                    span.record("status", 400)
                        .record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                })?;
            let answer = super::handle::ast_to_hcl(ui_ast_to_hcl_dto, &tree)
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
            if bytes.len() != std::mem::size_of::<UiAstToHclDto>() {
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
                std::ptr::read_unaligned(bytes.as_ptr() as *const UiAstToHclDto)
            });
        }
    }
    span.record("status", 400).record("message", "no 'file' field in the form");
    Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
}
