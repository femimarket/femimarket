use crate::db_service::DbService;

use crate::care::shifts::update_rule::ShiftUpdateRule;
use crate::care::shifts::Shift;

pub(crate) async fn update_rule(db_service: &impl DbService, id: i64, updated_by: i64, body: ShiftUpdateRule) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Shift>(id).await? {
        Some(stored) => {
            let shift = db_service
                .update_with_id(Shift {
                    status: body.status,
                    shift_type: body.shift_type,
                    earliest_start: body.earliest_start,
                    latest_start: body.latest_start,
                    ideal_start: body.ideal_start,
                    permissioned_from: body.permissioned_from,
                    permissioned_to: body.permissioned_to,
                    duration_mins: body.duration_mins,
                    max_late_mins: body.max_late_mins,
                    weight: body.weight,
                    max_early_leave_min: body.max_early_leave_min,
                    staffs_early_leave_count: body.staffs_early_leave_count,
                    gender: body.gender,
                    staffs_required: body.staffs_required,
                    reason: body.reason,
                    updated_by,
                    updated_at: chrono::Utc::now(),
                    ..stored
                })
                .await?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
