use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::shifts::get::rota::ShiftGetRota;
use crate::shifts::{Shift, Status};
use crate::users::User;

pub(crate) async fn my_rota(db_service: &SurrealDbService, user_id: i64) -> Result<Vec<ShiftGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let company_id = db_service
        .id::<User>("users", user_id)
        .await?
        .and_then(|user| user.company_id)
        .ok_or_else(|| format!("user {user_id} has no company_id"))?;
    let users = db_service.filter1::<User, i64>("users", "company_id", company_id).await?;
    let company = db_service.id::<User>("users", company_id).await?;
    Ok(db_service
        .filter1::<Shift, i64>("shifts", "parent_id", company_id)
        .await?
        .into_iter()
        .filter(|shift| shift.status == Status::Proposed && (shift.staff1_id == Some(user_id) || shift.staff2_id == Some(user_id)))
        .filter_map(|shift| {
            Some(ShiftGetRota {
                service_user: users
                    .iter()
                    .find(|user| user.id == shift.service_user_id)
                    .map(|user| User {
                        date_of_birth: None,
                        address_line1: None,
                        address_line2: None,
                        town: None,
                        postcode: None,
                        country: None,
                        username: None,
                        password: None,
                        matrix_id: None,
                        ..user.clone()
                    })?,
                parent: company
                    .as_ref()
                    .map(|user| User {
                        date_of_birth: None,
                        address_line1: None,
                        address_line2: None,
                        town: None,
                        postcode: None,
                        country: None,
                        username: None,
                        password: None,
                        matrix_id: None,
                        ..user.clone()
                    })?,
                staffs: users
                    .iter()
                    .filter(|user| shift.staff1_id == Some(user.id) || shift.staff2_id == Some(user.id))
                    .map(|user| User {
                        date_of_birth: None,
                        address_line1: None,
                        address_line2: None,
                        town: None,
                        postcode: None,
                        country: None,
                        username: None,
                        password: None,
                        matrix_id: None,
                        ..user.clone()
                    })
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
