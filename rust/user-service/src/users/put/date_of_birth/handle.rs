use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::put::date_of_birth::UserPutDateOfBirth;
use crate::users::User;

pub(crate) async fn date_of_birth(db: &surrealdb::Surreal<surrealdb::engine::any::Any>, db_service: &SurrealDbService, id: i64, updated_by: i64, body: UserPutDateOfBirth) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<User>("users", id).await? {
        Some(stored) => {
            let user = db_service
                .update_with_id("users", User {
                    date_of_birth: Some(body.date_of_birth),
                    reason: body.reason,
                    updated_by,
                    updated_at: chrono::Utc::now(),
                    ..stored
                })
                .await?;
            Ok(Some(User { password: None, ..user }))
        }
        None => Ok(None),
    }
}
