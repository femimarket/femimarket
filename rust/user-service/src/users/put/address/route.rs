use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::users::put::address::UserPutAddress;
use crate::users::route::Me;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/users/{id}/address", axum::routing::put(address))
}

#[utoipa::path(
    put,
    path = "/users/{id}/address",
    tag = "users",
    params(("id" = String, Path)),
    request_body = UserPutAddress,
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
pub(crate) async fn address(
    State(pool): State<Pool>,
    me: Me,
    Path(id): Path<String>,
    Json(body): Json<UserPutAddress>,
) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.user.id));
    if me.user.user_type != UserType::Management && me.user.id != id {
        span.record("status", 403).record("message", "management may set any address, everyone else only their own");
        return Err((StatusCode::FORBIDDEN, "management may set any address, everyone else only their own".to_string()));
    }
    super::handle::address(&pool, id.clone(), me.user.id.clone(), body)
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
