use crate::db_service::DbService;

use crate::care::list_rota_shift::CareListRotaShift;

pub(crate) async fn get_rota_shift(db_service: &impl DbService, assigned_to_id: u64) -> Result<Option<CareListRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareListRotaShift>(assigned_to_id).await.map_err(|error| format!("{error:?}"))?)
}
