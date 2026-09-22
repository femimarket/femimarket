use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::users::UserQuery;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/users/list-users", axum::routing::get(list_users))
}

#[utoipa::path(
    get,
    path = "/users/list-users",
    tag = "users",
    params(UserQuery),
    responses((status = OK, body = Vec<User>), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_users(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Query(query): Query<UserQuery>,
) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    let caller = crate::users::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
    let management = caller.user_type == UserType::Management;
    if !management && query.id != Some(caller.id) {
        return Err((StatusCode::FORBIDDEN, "only management may list other users".to_string()));
    }
    super::handle::list_users(&state.db_service, query)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
