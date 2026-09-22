use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use crate::commands::serve::AppState;
use crate::users::User;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/users/login-anonymously", axum::routing::post(login_anonymously))
}

#[utoipa::path(
    post,
    path = "/users/login-anonymously",
    tag = "users",
    responses((status = OK, body = User)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn login_anonymously(State(state): State<AppState>) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    super::handle::login_anonymously(&state.db_service, &mut state.id_service.clone())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|user| {
            span.record("user", tracing::field::display(&user.id));
            span.record("status", 200);
            Json(user)
        })
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })
}
