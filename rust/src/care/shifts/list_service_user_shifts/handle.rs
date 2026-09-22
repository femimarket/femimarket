use crate::db_service::DbService;

use crate::care::shifts::Shift;

pub(crate) async fn list_service_user_shifts(db_service: &impl DbService, id: i64) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut shifts = db_service.filter1::<Shift, i64>("service_user_id", id).await?;
    shifts.sort_by_key(|shift| (shift.availability as usize % 5, shift.availability as usize));
    Ok(shifts)
}
