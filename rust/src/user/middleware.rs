use axum::http::StatusCode;
use crate::db_service::DbService;
use crate::user::list_id::UserListId;
pub(crate) async fn require(
    db_service: &impl DbService,
    token: &str,
    span: &tracing::Span,
    user_type_mask: u8,
    message: &'static str,
) -> Result<UserListId, (StatusCode, &'static str)> {
    let mut me: UserListId = unsafe { std::mem::zeroed() };
    me.password
        .get_mut(..token.len())
        .ok_or_else(|| {
            span.record("status", 401).record("message", "no user with this password");
            (StatusCode::UNAUTHORIZED, "no user with this password")
        })?
        .copy_from_slice(token.as_bytes());
    let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = crate::user::list_id::handle::list_id(
            db_service,
            &me,
            (UserListId::OP_EQ as u64) << (3 * UserListId::FIELD_PASSWORD),
            &mut found,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })?;
    if count == 0 {
        span.record("status", 401).record("message", "no user with this password");
        return Err((StatusCode::UNAUTHORIZED, "no user with this password"));
    }
    let user = unsafe { found[0].assume_init_read() };
    span.record("user", tracing::field::display(&user.id));
    if user_type_mask & (1 << user.user_type) == 0 {
        span.record("status", 403).record("message", message);
        return Err((StatusCode::FORBIDDEN, message));
    }
    Ok(user)
}
