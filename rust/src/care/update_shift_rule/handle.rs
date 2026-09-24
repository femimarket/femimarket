use crate::db_service::DbService;

use crate::care::list_shift::CareListShift;
use crate::care::update_shift_rule::CareUpdateShiftRule;

pub(crate) async fn update_shift_rule(db_service: &impl DbService, id: u64, updated_by: u64, body: CareUpdateShiftRule) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.status = body.status;
            shift.set_shift_type(body.shift_type());
            shift.set_earliest_start(body.earliest_start());
            shift.set_latest_start(body.latest_start());
            shift.set_ideal_start(body.ideal_start());
            shift.set_permissioned_from(body.permissioned_from());
            shift.set_permissioned_to(body.permissioned_to());
            shift.set_duration_mins(body.duration_mins());
            shift.set_max_late_mins(body.max_late_mins());
            shift.weight = body.weight;
            shift.max_early_leave_min = body.max_early_leave_min;
            shift.staffs_early_leave_count = body.staffs_early_leave_count;
            shift.set_gender(body.gender());
            shift.staffs_required = body.staffs_required;
            shift.reason = body.reason;
            shift.updated_by = updated_by;
            shift.updated_at = chrono::Utc::now().timestamp();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
