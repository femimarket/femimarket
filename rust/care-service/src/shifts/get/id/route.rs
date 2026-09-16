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
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<String>,
) -> Result<Json<Shift>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let user = user_service::users::get::me::handle::request(&state.user_url, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 401).record("message", tracing::field::display(&error));
            (StatusCode::UNAUTHORIZED, error.to_string())
        })?;
    span.record("user", tracing::field::display(&user.id));
    let shift = super::handle::id(&state.pool, &id)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&id));
            (StatusCode::NOT_FOUND, format!("no shift {id}"))
        })?;
    let management = user.user_type == UserType::Management && user.company_id.as_deref() == Some(shift.parent_id.as_str());
    if !management && user.id != shift.service_user_id {
        span.record("status", 403).record("message", "only the owner or management may read a shift");
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a shift".to_string()));
    }
    span.record("status", 200);
    Ok(Json(shift))
}
