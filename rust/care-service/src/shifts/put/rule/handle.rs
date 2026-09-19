use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::shifts::put::rule::ShiftPutRule;
use crate::shifts::Shift;

pub(crate) async fn rule(db: &surrealdb::Surreal<surrealdb::engine::any::Any>, db_service: &SurrealDbService, id: i64, updated_by: i64, body: ShiftPutRule) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Shift>("shifts", id).await? {
        Some(stored) => {
            let shift = db_service
                .update_with_id("shifts", Shift {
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
