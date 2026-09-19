use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::shifts::Shift;

pub(crate) async fn service_user(db_service: &SurrealDbService, id: i64) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut shifts = db_service.filter1::<Shift, i64>("shifts", "service_user_id", id).await?;
    shifts.sort_by_key(|shift| (shift.availability as usize % 5, shift.availability as usize));
    Ok(shifts)
}
