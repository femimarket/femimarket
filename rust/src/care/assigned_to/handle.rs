use crate::db_service::DbService;

use crate::care::assigned_to::CareAssignedTo;

pub(crate) async fn assigned_to(db_service: &impl DbService, id: u64) -> Result<Option<CareAssignedTo>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareAssignedTo>(id).await.map_err(|error| format!("{error:?}"))?)
}
