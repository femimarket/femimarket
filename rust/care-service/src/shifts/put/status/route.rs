use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::shifts::put::status::ShiftPutStatus;
use crate::shifts::Shift;
use crate::users::route::Me;
use crate::users::UserType;

pub(crate) fn route() -> Router<Pool> {
    Router::new().route("/shifts/{id}/status", axum::routing::put(status))
}

#[utoipa::path(
    put,
    path = "/shifts/{id}/status",
    tag = "shifts",
    params(("id" = String, Path)),
    request_body = ShiftPutStatus,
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
pub(crate) async fn status(
    State(pool): State<Pool>,
    me: Me,
    Path(id): Path<String>,
    Json(body): Json<ShiftPutStatus>,
) -> Result<Json<Shift>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    let target = crate::shifts::get::id::handle::id(&pool, &id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let Some(management) = me.users.iter().find(|user| {
        user.user_type == UserType::Management && user.company_id.as_deref() == Some(target.parent_id.as_str())
    }) else {
        span.record("status", 403).record("message", "only management may set a shift status");
        return Err((StatusCode::FORBIDDEN, "only management may set a shift status".to_string()));
    };
    super::handle::status(&pool, id.clone(), management.id.clone(), body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|shift| {
            span.record("status", 200);
            Json(shift)
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })
}
