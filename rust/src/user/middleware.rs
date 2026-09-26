use axum::http::StatusCode;

use crate::db_service::DbService;
use crate::user::list_user::UserListUser;

pub(crate) async fn require_management(
    db_service: &impl DbService,
    token: &str,
    span: &tracing::Span,
    message: &str,
) -> Result<UserListUser, (StatusCode, String)> {
    let user = crate::user::get_me::handle::get_me(db_service, token)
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
    if user.user_type != UserListUser::USER_TYPE_MANAGEMENT {
        span.record("status", 403).record("message", message);
        return Err((StatusCode::FORBIDDEN, message.to_string()));
    }
    Ok(user)
}
