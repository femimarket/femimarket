use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::users::put::date_of_birth::UserPutDateOfBirth;
use crate::users::route::Me;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/users/{id}/date-of-birth", axum::routing::put(date_of_birth))
}

#[utoipa::path(
    put,
    path = "/users/{id}/date-of-birth",
    tag = "users",
    params(("id" = String, Path)),
    request_body = UserPutDateOfBirth,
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
pub(crate) async fn date_of_birth(
    State(pool): State<Pool>,
    me: Me,
    Path(id): Path<String>,
    Json(body): Json<UserPutDateOfBirth>,
) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    let Some(management) = me.users.iter().find(|user| user.user_type == UserType::Management) else {
        span.record("status", 403).record("message", "only management may set a date of birth");
        return Err((StatusCode::FORBIDDEN, "only management may set a date of birth".to_string()));
    };
    super::handle::date_of_birth(&pool, id.clone(), management.id.clone(), body)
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
