use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use crate::db_service::DbService;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/validate-rota", axum::routing::post(validate_rota))
}
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn validate_rota(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    let user_list_id = state
        .require(
            bearer.token(),
            &span,
            crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
            "only management may validate a rota",
        )
        .await?;
    let answer = super::handle::validate_rota(
            state.database.as_ref(),
            user_list_id.id,
            &body,
        )
        .await
        .map_err(|(status, error)| {
            span.record("status", status.as_u16())
                .record(
                    "message",
                    tracing::field::display(
                        format_args!("{error}, got {} bytes", body.len()),
                    ),
                );
            (status, error)
        })?;
    span.record("status", 200);
    Ok(axum::response::Response::new(axum::body::Body::from(answer)))
}
