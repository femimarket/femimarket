use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::shifts::Shift;
use crate::users::route::Me;
use crate::users::UserType;

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/shifts/{id}", axum::routing::get(id))
}

#[utoipa::path(
    get,
    path = "/shifts/{id}",
    tag = "shifts",
    params(("id" = String, Path)),
    responses((status = OK, body = Shift), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn id(
    State(pool): State<Pool>,
    me: Me,
    Path(id): Path<String>,
) -> Result<Json<Shift>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    let shift = super::handle::id(&pool, &id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let management = me.users.iter().any(|user| {
        user.user_type == UserType::Management && user.company_id.as_deref() == Some(shift.parent_id.as_str())
    });
    if !management && !me.users.iter().any(|mine| mine.id == shift.service_user_id) {
        span.record("status", 403).record("message", "only the owner or management may read a shift");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a shift".to_string()));
    }
    span.record("status", 200);
    Ok(Json(shift))
}
