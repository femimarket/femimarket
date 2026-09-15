use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::users::route::Me;
use crate::users::User;

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/users/me", axum::routing::get(me))
}

#[utoipa::path(
    get,
    path = "/users/me",
    tag = "users",
    security(("bearer" = [])),
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn me(me: Me) -> Json<User> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.user.id));
    span.record("status", 200);
    Json(me.user)
}
