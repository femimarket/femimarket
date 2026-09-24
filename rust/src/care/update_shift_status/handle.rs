use crate::db_service::DbService;

use crate::care::list_shift::CareListShift;
use crate::care::update_shift_status::CareUpdateShiftStatus;

pub(crate) async fn update_shift_status(
    db_service: &impl DbService,
    id: u64,
    updated_by: u64,
    body: CareUpdateShiftStatus,
) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.status = body.status;
            shift.reason = body.reason;
            shift.updated_by = updated_by;
            shift.updated_at = chrono::Utc::now().timestamp();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
