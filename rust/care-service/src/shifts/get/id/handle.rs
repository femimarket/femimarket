use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::shifts::Shift;

pub(crate) async fn id(db_service: &SurrealDbService, id: i64) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    db_service.id::<Shift>("shifts", id).await
}
