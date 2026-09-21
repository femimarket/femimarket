use db_service::DbService;

use crate::users::get::UserGetQuery;
use crate::users::User;

pub(crate) async fn list(db_service: &impl DbService, query: UserGetQuery) -> Result<Vec<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(match query.id {
        Some(id) => db_service.id::<User>(id).await?.into_iter().collect::<Vec<_>>(),
        None => db_service.limit1000::<User>().await?,
    }
    .into_iter()
    .map(|user| User { password: None, ..user })
    .collect())
}
