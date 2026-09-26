use crate::db_service::DbService;

use crate::care::list_assigned_to::CareListAssignedTo;

pub(crate) async fn get_assigned_to(db_service: &impl DbService, assigned_to_id: u64) -> Result<Option<CareListAssignedTo>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareListAssignedTo>(assigned_to_id).await.map_err(|error| format!("{error:?}"))?)
}
