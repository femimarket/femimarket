use crate::db_service::DbService;

use crate::user::update_date_of_birth::UserUpdateDateOfBirth;
use crate::user::User;

pub(crate) async fn update_date_of_birth(db_service: &impl DbService, id: i64, updated_by: i64, body: UserUpdateDateOfBirth) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<User>(id).await? {
        Some(stored) => {
            let user = db_service
                .update_with_id(User {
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
