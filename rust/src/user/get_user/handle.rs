use crate::db_service::DbService;

use crate::user::User;

pub async fn get_user(db_service: &impl DbService, id: i64) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service
        .id::<User>(id)
        .await?
        .map(|user| User { password: None, ..user }))
}
