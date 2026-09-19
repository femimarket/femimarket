use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::User;

pub(crate) async fn id(db: &surrealdb::Surreal<surrealdb::engine::any::Any>, db_service: &SurrealDbService, user: User) -> Result<User, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(stored) = db_service.id::<User>("users", user.id).await? {
        db_service
            .update_with_id("users", User {
                user_type: user.user_type.clone(),
                first_name: user.first_name.clone(),
                last_name: user.last_name.clone(),
                reason: user.reason.clone(),
                updated_by: user.updated_by,
                updated_at: chrono::Utc::now(),
                ..stored
            })
            .await?;
    }
    Ok(user)
}
