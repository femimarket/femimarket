use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;

use crate::commands::serve::AppState;
use crate::user::list_user::UserListUser as User;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/login-anonymously", axum::routing::post(login_anonymously))
}

#[utoipa::path(
    post,
    path = "/login-anonymously",
    tag = "users",
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream")),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn login_anonymously(State(state): State<AppState>) -> Result<axum::response::Response, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = super::handle::login_anonymously(state.database.user_list_user())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    span.record("status", 200);
    let bytes = unsafe { std::slice::from_raw_parts(&user as *const User as *const u8, std::mem::size_of::<User>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
