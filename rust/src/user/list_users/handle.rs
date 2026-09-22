use crate::db_service::DbService;

use crate::user::UserQuery;
use crate::user::User;

pub(crate) async fn list_users(db_service: &impl DbService, query: UserQuery) -> Result<Vec<User>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(match query.id {
        Some(id) => db_service.id::<User>(id).await?.into_iter().collect::<Vec<_>>(),
        None => db_service.limit1000::<User>().await?,
    }
    .into_iter()
    .map(|user| User { password: None, ..user })
    .collect())
}
