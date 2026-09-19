use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::User;

pub async fn id(db_service: &SurrealDbService, id: i64) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service
        .id::<User>("users", id)
        .await?
        .map(|user| User { password: None, ..user }))
}
