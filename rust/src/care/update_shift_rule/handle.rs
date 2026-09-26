use crate::db_service::DbService;

use crate::care::list_shift::CareListShift;
use crate::care::update_shift_rule::CareUpdateShiftRule;

pub(crate) async fn update_shift_rule(db_service: &impl DbService, id: u64, body: CareUpdateShiftRule) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.earliest_start = body.earliest_start;
            shift.latest_start = body.latest_start;
            shift.ideal_start = body.ideal_start;
            shift.permissioned_from = body.permissioned_from;
            shift.permissioned_to = body.permissioned_to;
            shift.duration_mins = body.duration_mins;
            shift.max_late_mins = body.max_late_mins;
            shift.weight = body.weight;
            shift.max_early_leave_min = body.max_early_leave_min;
            shift.staffs_early_leave_count = body.staffs_early_leave_count;
            shift.staffs_required = body.staffs_required;
            shift.availability = body.availability;
            shift.shift_type = body.shift_type;
            shift.gender = body.gender;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
