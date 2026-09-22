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
    Router::new().route("/users/{id}/update-user", axum::routing::post(update_user))
}

#[utoipa::path(
    post,
    path = "/users/{id}/update-user",
    tag = "users",
    params(("id" = i64, Path)),
    request_body = User,
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn update_user(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Path(id): Path<i64>,
    Json(user): Json<User>,
) -> Result<Json<User>, (StatusCode, String)> {
    let caller = crate::users::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let target = crate::users::get_user::handle::get_user(&state.db_service, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no user {id}")))?;
    let user = if caller.user_type == UserType::Management {
        User {
            user_type: user.user_type,
            first_name: user.first_name,
            last_name: user.last_name,
            updated_by: caller.id,
            ..target
        }
    } else if caller.id == target.id {
        User {
            first_name: user.first_name,
            last_name: user.last_name,
            updated_by: caller.id,
            ..target
        }
    } else {
        return Err((StatusCode::FORBIDDEN, "only the owner or management may update a user".to_string()));
    };
    super::handle::update_user(&state.db_service, user)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
