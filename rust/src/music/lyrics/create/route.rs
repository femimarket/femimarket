use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::music::lyrics::Lyrics;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/lyrics/create", axum::routing::post(create))
}

#[utoipa::path(
    post,
    path = "/lyrics/create",
    tag = "lyrics",
    security(("bearer" = [])),
    request_body = super::LyricsCreate,
    responses((status = OK, body = Lyrics), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn create(
    State(state): State<AppState>,
    bearer: Option<TypedHeader<Authorization<Bearer>>>,
    Json(body): Json<super::LyricsCreate>,
) -> Result<Json<Lyrics>, (StatusCode, String)> {
    let span = tracing::Span::current();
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

    super::handle::create(&state, &mut state.id_service.clone(), body)
        .await
        .map(|lyrics| {
            span.record("status", 200);
            Json(lyrics)
        })
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })
}
