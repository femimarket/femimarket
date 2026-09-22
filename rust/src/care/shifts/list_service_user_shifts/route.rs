use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::care::shifts::Shift;
use crate::user::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/list-service-user-shifts/{id}", axum::routing::get(list_service_user_shifts))
}

#[utoipa::path(
    get,
    path = "/shifts/list-service-user-shifts/{id}",
    tag = "shifts",
    params(("id" = i64, Path)),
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
pub(crate) async fn list_service_user_shifts(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<Shift>>, (StatusCode, String)> {
    let span = tracing::Span::current();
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
    let target = crate::user::get_user::handle::get_user(&state.db_service, id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no user {id}"))
        })?;
    let management = user.user_type == UserType::Management && target.company_id.is_some() && user.company_id == target.company_id;
    if !management && user.id != target.id {
        span.record("status", 403).record("message", "only the owner or management may read a service user's shifts");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a service user's shifts".to_string()));
    }
    super::handle::list_service_user_shifts(&state.db_service, id)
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
