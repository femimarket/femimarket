use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/users/matrix-id/{matrix_id}", axum::routing::get(matrix_id))
}

#[utoipa::path(
    get,
    path = "/users/matrix-id/{matrix_id}",
    tag = "users",
    params(("matrix_id" = String, Path)),
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn matrix_id(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(matrix_id): Path<String>,
) -> Result<Json<User>, (StatusCode, String)> {
    let caller = crate::users::get::me::handle::me(&state.pool, bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let user = super::handle::matrix_id(&state.pool, &matrix_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no user with matrix id {matrix_id}")))?;
    let management = caller.user_type == UserType::Management;
    if !management && caller.id != user.id {
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a user".to_string()));
    }
    Ok(Json(user))
}
