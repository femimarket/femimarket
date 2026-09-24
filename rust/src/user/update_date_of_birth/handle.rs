use crate::db_service::DbService;

use crate::user::update_date_of_birth::UserUpdateDateOfBirth;
use crate::user::list_user::UserListUser;

pub(crate) async fn update_date_of_birth(db_service: &impl DbService, id: u64, updated_by: u64, body: UserUpdateDateOfBirth) -> Result<Option<UserListUser>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<UserListUser>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut user) => {
            user.set_date_of_birth(Some(body.date_of_birth));
            user.reason = body.reason;
            user.updated_by = updated_by;
            user.updated_at = chrono::Utc::now().timestamp();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&user as *const UserListUser) as *const u8, std::mem::size_of::<UserListUser>()) }).await.map_err(|error| format!("{error:?}"))?;
            user.set_password(None);
            Ok(Some(user))
        }
        None => Ok(None),
    }
}
