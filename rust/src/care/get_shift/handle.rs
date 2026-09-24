use crate::db_service::DbService;

use crate::care::list_shift::CareListShift;

pub(crate) async fn get_shift(db_service: &impl DbService, id: u64) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))?)
}
