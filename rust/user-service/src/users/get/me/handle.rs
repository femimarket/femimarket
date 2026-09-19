use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::User;

pub(crate) async fn me(db_service: &SurrealDbService, password: &str) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service
        .filter1::<User, String>("users", "password", password.to_string())
        .await?
        .into_iter()
        .next())
}

pub async fn request(user_url: &str, password: &str) -> Result<User, reqwest::Error> {
    reqwest::Client::new()
        .get(format!("{user_url}/users/me"))
        .bearer_auth(password)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}
