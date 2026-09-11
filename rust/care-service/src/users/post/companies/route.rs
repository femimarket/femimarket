use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::users::post::companies::UserPostCompany;
use crate::users::route::Me;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/users/companies", axum::routing::post(companies))
}

#[utoipa::path(
    post,
    path = "/users/companies",
    tag = "users",
    request_body = UserPostCompany,
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn companies(
    State(pool): State<Pool>,
    me: Me,
    Json(body): Json<UserPostCompany>,
) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    let Some(management) = me.users.iter().find(|user| user.user_type == UserType::Management) else {
        span.record("status", 403).record("message", "only management may create companies");
        return Err((StatusCode::FORBIDDEN, "only management may create companies".to_string()));
    };
    super::handle::companies(&pool, management.id.clone(), body)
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
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })
}
