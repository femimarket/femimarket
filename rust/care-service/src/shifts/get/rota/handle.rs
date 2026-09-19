use db_service::surreal::SurrealDbService;
use db_service::DbService;

use super::ShiftGetRota;
use crate::shifts::{Shift, Status};
use crate::users::User;

pub(crate) async fn rota(db_service: &SurrealDbService) -> Result<Vec<ShiftGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let users = db_service.limit1000::<User>("users").await?;
    Ok(db_service
        .limit1000::<Shift>("shifts")
        .await?
        .into_iter()
        .filter(|shift| shift.status != Status::Draft)
        .filter_map(|shift| {
            Some(ShiftGetRota {
                service_user: users
                    .iter()
                    .find(|user| user.id == shift.service_user_id)
                    .map(|user| User { password: None, ..user.clone() })?,
                parent: users
                    .iter()
                    .find(|user| user.id == shift.parent_id)
                    .map(|user| User { password: None, ..user.clone() })?,
                staffs: users
                    .iter()
                    .filter(|user| shift.staff1_id == Some(user.id) || shift.staff2_id == Some(user.id))
                    .map(|user| User { password: None, ..user.clone() })
                    .collect(),
                id: shift.id,
                availability: shift.availability,
                shift_type: shift.shift_type,
                earliest_start: shift.earliest_start,
                latest_start: shift.latest_start,
                ideal_start: shift.ideal_start,
                permissioned_from: shift.permissioned_from,
                permissioned_to: shift.permissioned_to,
                duration_mins: shift.duration_mins,
                max_late_mins: shift.max_late_mins,
                start_time: shift.start_time,
                end_time: shift.end_time,
                weight: shift.weight,
                max_early_leave_min: shift.max_early_leave_min,
                staffs_early_leave_count: shift.staffs_early_leave_count,
                gender: shift.gender,
                staffs_required: shift.staffs_required,
                status: shift.status,
                reason: shift.reason,
                created_by: shift.created_by,
                updated_by: shift.updated_by,
                created_at: shift.created_at,
                updated_at: shift.updated_at,
            })
        })
        .collect())
}
