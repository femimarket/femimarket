use crate::db_service::DbService;

use crate::user::update_address::UserUpdateAddress;
use crate::user::list_user::UserListUser as User;

pub(crate) async fn update_address(db_service: &impl DbService, id: u64, updated_by: u64, body: UserUpdateAddress) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<User>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut user) => {
            user.set_address_line1(body.address_line1());
            user.set_address_line2(body.address_line2());
            user.set_town(body.town());
            user.set_postcode(body.postcode());
            user.set_country(body.country());
            user.reason = body.reason;
            user.updated_by = updated_by;
            user.updated_at = chrono::Utc::now().timestamp();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&user as *const User) as *const u8, std::mem::size_of::<User>()) }).await.map_err(|error| format!("{error:?}"))?;
            user.set_password(None);
            Ok(Some(user))
        }
        None => Ok(None),
    }
}
