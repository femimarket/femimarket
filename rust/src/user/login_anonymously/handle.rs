use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::user::list_user::UserListUser as User;

pub(crate) async fn login_anonymously(db_service: &(impl DbService + IdService)) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let now = chrono::Utc::now().timestamp();
    let mut reason = [0u8; 32];
    reason[..b"logged in anonymously".len()].copy_from_slice(b"logged in anonymously");
    let mut user: User = unsafe { std::mem::zeroed() };
    user.id = next_id.id();
    user.user_type = User::USER_TYPE_CANDIDATE;
    user.reason = reason;
    user.created_by = next_id.id();
    user.updated_by = next_id.id();
    user.created_at = now;
    user.updated_at = now;
    user.set_username(Some(uuid::Uuid::new_v4().simple().to_string().as_bytes()[..16].try_into()?));
    user.set_password(Some(uuid::Uuid::new_v4().simple().to_string().as_bytes().try_into()?));
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&user as *const User) as *const u8, std::mem::size_of::<User>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(Some(user))
}
