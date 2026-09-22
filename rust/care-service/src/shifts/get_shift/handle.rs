use db_service::DbService;

use crate::shifts::Shift;

pub(crate) async fn get_shift(db_service: &impl DbService, id: i64) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    db_service.id(id).await
}
