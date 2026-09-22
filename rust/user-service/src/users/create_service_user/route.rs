use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;

use crate::commands::serve::AppState;
use crate::users::create_service_user::UserCreateServiceUser;
use crate::users::{User, UserType};

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/users/create-service-user", axum::routing::post(create_service_user))
}

#[utoipa::path(
    post,
    path = "/users/create-service-user",
    tag = "users",
    request_body = UserCreateServiceUser,
    responses((status = OK, body = User), (status = UNAUTHORIZED, body = String), (status = FORBIDDEN, body = String)),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn create_service_user(
    State(state): State<AppState>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
    Json(body): Json<UserCreateServiceUser>,
) -> Result<Json<User>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let caller = crate::users::get_me::handle::get_me(&state.db_service, bearer.token())
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password".to_string())
        })?;
    span.record("user", tracing::field::display(&caller.id));
    if caller.user_type != UserType::Management {
        span.record("status", 403).record("message", "only management may create service users");
        return Err((StatusCode::FORBIDDEN, "only management may create service users".to_string()));
    }
    super::handle::create_service_user(&state.db_service, &mut state.id_service.clone(), caller.id, caller.company_id, body)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|user| {
            span.record("status", 200);
            Json(user)
        })
        .ok_or_else(|| {
            span.record("status", 500).record("message", "insert returned no row");
            (StatusCode::INTERNAL_SERVER_ERROR, "insert returned no row".to_string())
        })
}
