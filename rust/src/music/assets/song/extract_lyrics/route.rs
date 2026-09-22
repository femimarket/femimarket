use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/assets/song/{id}/extract-lyrics", axum::routing::post(extract_lyrics))
}

#[utoipa::path(
    post,
    path = "/assets/song/{id}/extract-lyrics",
    tag = "assets",
    security(("bearer" = [])),
    params(("id" = i64, Path)),
    responses((status = OK, body = String), (status = UNAUTHORIZED, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        id = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn extract_lyrics(
    State(state): State<AppState>,
    bearer: Option<TypedHeader<Authorization<Bearer>>>,
    Path(id): Path<i64>,
) -> Result<String, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("id", id);
    let TypedHeader(Authorization(bearer)) = bearer.ok_or_else(|| {
        span.record("status", 401).record("message", "no bearer token on the request");
        (StatusCode::UNAUTHORIZED, "no bearer token on the request".to_string())
    })?;
    let user = crate::user::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));

    super::handle::extract_lyrics(&state, id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|lyrics| {
            span.record("status", 200);
            lyrics
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(format!("no lyrics to extract from song {id}")));
            (StatusCode::NOT_FOUND, format!("no lyrics to extract from song {id}"))
        })
}
