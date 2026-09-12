use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::shifts::Shift;
use crate::users::route::Me;
use crate::users::UserType;

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/shifts/service-user/{id}", axum::routing::get(service_user))
}

#[utoipa::path(
    get,
    path = "/shifts/service-user/{id}",
    tag = "shifts",
    params(("id" = String, Path)),
    responses((status = OK, body = Vec<Shift>), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn service_user(
    State(pool): State<Pool>,
    me: Me,
    Path(id): Path<String>,
) -> Result<Json<Vec<Shift>>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    let target = crate::users::get::id::handle::id(&pool, &id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no user {id}"))
        })?;
    let management = me.users.iter().any(|user| {
        user.user_type == UserType::Management && target.company_id.is_some() && user.company_id == target.company_id
    });
    if !management && !me.users.iter().any(|mine| mine.id == target.id) {
        span.record("status", 403).record("message", "only the owner or management may read a service user's shifts");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a service user's shifts".to_string()));
    }
    super::handle::service_user(&pool, &id)
        .await
        .map(|shifts| {
            span.record("status", 200);
            Json(shifts)
        })
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })
}
