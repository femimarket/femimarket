use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use super::ReplyPostReply;
use crate::commands::serve::AppState;
use crate::replies::Reply;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/replies/reply", axum::routing::post(reply))
}

#[utoipa::path(
    post,
    path = "/replies/reply",
    tag = "replies",
    request_body = ReplyPostReply,
    responses((status = OK, body = Reply), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn reply(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Json(body): Json<ReplyPostReply>,
) -> Result<Json<Reply>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let reply = super::handle::reply(&state.db, &state.db_service, state.lock.clone(), user.id, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })?;
    span.record("status", 200);
    Ok(Json(reply))
}
