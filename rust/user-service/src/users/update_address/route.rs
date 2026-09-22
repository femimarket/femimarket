use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::users::update_address::UserUpdateAddress;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/users/{id}/update-address", axum::routing::post(update_address))
}

#[utoipa::path(
    post,
    path = "/users/{id}/update-address",
    tag = "users",
    params(("id" = i64, Path)),
    request_body = UserUpdateAddress,
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn update_address(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
    Json(body): Json<UserUpdateAddress>,
) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let caller = crate::users::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&caller.id));
    if caller.user_type != UserType::Management && caller.id != id {
        span.record("status", 403).record("message", "management may set any address, everyone else only their own");
        return Err((StatusCode::FORBIDDEN, "management may set any address, everyone else only their own".to_string()));
    }
    super::handle::update_address(&state.db_service, id, caller.id, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|user| {
            span.record("status", 200);
            Json(user)
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no user {id}"))
        })
}
