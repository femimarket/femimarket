use crate::db_service::DbService;

use crate::care::shifts::Shift;
use crate::care::shifts::update_status::ShiftUpdateStatus;

pub(crate) async fn update_status(
    db_service: &impl DbService,
    id: u64,
    updated_by: u64,
    body: ShiftUpdateStatus,
) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Shift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.status = body.status;
            shift.reason = body.reason;
            shift.updated_by = updated_by;
            shift.updated_at = chrono::Utc::now().timestamp();
            db_service.update_with_id(id, &shift).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
