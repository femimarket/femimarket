pub mod handle;
pub mod route;

use crate::shifts::{ShiftType, Status};
use crate::users::Gender;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ShiftPutRule {
    pub status: Status,
    pub shift_type: Option<ShiftType>,
    pub earliest_start: Option<chrono::NaiveTime>,
    pub latest_start: Option<chrono::NaiveTime>,
    pub ideal_start: Option<chrono::NaiveTime>,
    pub permissioned_from: Option<chrono::NaiveTime>,
    pub permissioned_to: Option<chrono::NaiveTime>,
    pub duration_mins: Option<i32>,
    pub max_late_mins: Option<i32>,
    pub start_time: Option<chrono::NaiveTime>,
    pub end_time: Option<chrono::NaiveTime>,
    pub weight: i32,
    pub max_early_leave_min: i32,
    pub staffs_early_leave_count: i32,
    pub gender: Option<Gender>,
    pub staffs_required: i32,
    pub reason: String,
}
