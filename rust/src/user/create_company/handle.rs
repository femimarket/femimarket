use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::user::create_company::UserCreateCompany;
use crate::user::list_user::UserListUser as User;

pub(crate) async fn create_company(
    db_service: &(impl DbService + IdService),
    created_by: u64,
    body: UserCreateCompany,
) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let now = chrono::Utc::now().timestamp();
    let mut user: User = unsafe { std::mem::zeroed() };
    user.id = next_id.id();
    user.user_type = User::USER_TYPE_COMPANY;
    user.set_first_name(Some(body.first_name));
    user.reason = body.reason;
    user.created_by = created_by;
    user.updated_by = created_by;
    user.created_at = now;
    user.updated_at = now;
    user.set_username(Some(uuid::Uuid::new_v4().simple().to_string().as_bytes()[..16].try_into()?));
    user.set_password(Some(uuid::Uuid::new_v4().simple().to_string().as_bytes().try_into()?));
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&user as *const User) as *const u8, std::mem::size_of::<User>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(Some(user))
}
