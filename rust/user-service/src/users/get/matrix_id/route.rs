use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use mysql_async::Pool;

use crate::users::route::Me;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<Pool> {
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
    State(pool): State<Pool>,
    me: Me,
    Path(matrix_id): Path<String>,
) -> Result<Json<User>, (StatusCode, String)> {
    let user = super::handle::matrix_id(&pool, &matrix_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no user with matrix id {matrix_id}")))?;
    let management = me.user.user_type == UserType::Management;
    if !management && me.user.id != user.id {
        return Err((StatusCode::FORBIDDEN, "only the owner or management may read a user".to_string()));
    }
    Ok(Json(user))
}
