use crate::db_service::DbService;

use crate::user::list_user::UserListUser as User;

pub async fn get_user(db_service: &impl DbService, id: u64) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service
        .id::<User>(id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .map(|mut user| {
            user.set_password(None);
            user
        }))
}
