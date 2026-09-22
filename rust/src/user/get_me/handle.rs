use crate::db_service::DbService;

use crate::user::User;

pub(crate) async fn get_me(db_service: &impl DbService, password: &str) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service
        .filter1::<User, String>("password", password.to_string())
        .await?
        .into_iter()
        .next())
}


