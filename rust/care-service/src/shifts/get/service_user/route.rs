use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::shifts::Shift;
use crate::users::UserType;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/service-user/{id}", axum::routing::get(service_user))
}

#[utoipa::path(
    get,
    path = "/shifts/service-user/{id}",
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
pub(crate) async fn service_user(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<Shift>>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let target = user_service::users::get::id::handle::id(&state.db_service, id)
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
    super::handle::service_user(&state.db_service, id)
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
