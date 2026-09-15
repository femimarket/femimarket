use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use user_service::users::route::Me;

use super::PostPostPost;
use crate::commands::serve::AppState;
use crate::posts::Post;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/posts/post", axum::routing::post(post))
}

#[utoipa::path(
    post,
    path = "/posts/post",
    tag = "posts",
    request_body = PostPostPost,
    responses((status = OK, body = Post), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn post(State(state): State<AppState>, me: Me, Json(body): Json<PostPostPost>) -> Result<Json<Post>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.user.id));
    let post = super::handle::post(&state.pool, me.user.id, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })?;
    reqwest::Client::new()
        .post(format!("{}/threads/thread", state.matrix_service_url))
        .json(&post)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?;
    span.record("status", 200);
    Ok(Json(post))
}
