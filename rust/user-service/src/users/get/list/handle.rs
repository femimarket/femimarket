use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::get::UserGetQuery;
use crate::users::User;

pub(crate) async fn list(db_service: &SurrealDbService, query: UserGetQuery) -> Result<Vec<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(match query.id {
        Some(id) => db_service.id::<User>("users", id).await?.into_iter().collect::<Vec<_>>(),
        None => db_service.limit1000::<User>("users").await?,
    }
    .into_iter()
    .map(|user| User { password: None, ..user })
    .collect())
}
