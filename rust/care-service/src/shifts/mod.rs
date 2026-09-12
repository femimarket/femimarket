//! The running list of shifts: every shift that exists or will exist is a
//! real, dated row - never a blueprint standing in for future shifts.
//!
//! A shift holds no opinions of its own about time, length or staffing: it
//! is a dated instantiation that points at the rules governing it. Changing
//! anything means appending a new rule (note mandatory) and repointing.

pub mod get;
pub mod put;
pub mod route;

use chrono::Timelike;
use mysql_async::prelude::{FromRow, FromValue};
use crate::users::{Availability, Gender};

#[derive(Clone, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string, rename_all = "snake_case")]
pub enum ShiftType {
    Breakfast30,
    Breakfast45,
    Breakfast60,
    Lunch30,
    Lunch45,
    Lunch60,
    Tea30,
    Tea45,
    Tea60,
    Bedtime30,
    Bedtime45,
    Bedtime60,
    LongHours,
    WakingNight,
    LiveIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum Status {
    Draft,
    Blueprint,
    Proposed,
    Active,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "shifts")]
pub struct Shift {
    pub id: String,
    pub service_user_id: String,
    pub parent_id: String,
    pub availability: Availability,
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
    pub staff1_id: Option<String>,
    pub staff2_id: Option<String>,
    pub staffs_required: i32,
    pub status: Status,
    pub reason: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

/// A shift joined with the time rule it points at and the client it serves:
/// one row from any query that JOINs care.shifts, care.time_rules and
/// care.clients on their ids.
#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async")]
pub struct ShiftTimeRuleClient {
    pub id: i32,
    pub client_id: i32,
    pub on_date: chrono::NaiveDate,
    pub time_rule_id: i32,
    pub whitelist_id: Option<i32>,
    pub blacklist_id: Option<i32>,
    pub preference_id: Option<i32>,
    pub double_up_id: Option<i32>,
    pub roundsys_pk: Option<String>,
    pub note: String,
    pub user_id: String,
    pub created_at: chrono::NaiveDateTime,
    pub cancelled_note: Option<String>,
    pub cancelled_at: Option<chrono::NaiveDateTime>,
    pub earliest_start: chrono::NaiveTime,
    pub latest_start: chrono::NaiveTime,
    pub ideal_start: Option<chrono::NaiveTime>,
    pub permissioned_from: Option<chrono::NaiveTime>,
    pub permissioned_to: Option<chrono::NaiveTime>,
    pub duration_mins: i32,
    pub max_late_mins: i32,
    pub call_type: ShiftType,
    pub client_name: String,
    pub client_postcode_id: String,
}

fn minutes(t: chrono::NaiveTime) -> i64 {
    t.hour() as i64 * 60 + t.minute() as i64
}

// impl ShiftTimeRuleClient {
//     pub fn earliest_start(&self) -> i64 {
//         minutes(self.earliest_start)
//     }
//
//     pub fn permissioned_from(&self) -> i64 {
//         match self.permissioned_from {
//             Some(t) => minutes(t),
//             None => self.earliest_start(),
//         }
//     }
//
//     pub fn permissioned_to(&self) -> i64 {
//         match self.permissioned_to {
//             Some(t) => minutes(t),
//             None => self.latest_start(),
//         }
//     }
//
//     pub fn latest_start(&self) -> i64 {
//         minutes(self.latest_start)
//     }
//
//     pub fn ideal_start(&self) -> Option<i64> {
//         self.ideal_start.map(minutes)
//     }
//
//     pub fn duration_mins(&self) -> i64 {
//         self.duration_mins as i64
//     }
//
//     pub fn max_late_mins(&self) -> i64 {
//         self.max_late_mins as i64
//     }
//
//     pub fn carers_required(&self, carer_rules: &[super::carer_rules::CarerRule]) -> i64 {
//         carer_rules.iter()
//             .filter(|r| r.shift_id == self.id && r.cancelled_at.is_none())
//             .count() as i64
//     }
//
//     pub fn postcode_id(&self) -> &str {
//         &self.client_postcode_id
//     }
//
//     pub fn critical_visit_rule(&self, rules: &[super::critical_visit_rules::CriticalVisitRule]) -> bool {
//         rules.iter().any(|r| r.client_id == self.client_id
//             && r.from_date <= self.on_date && self.on_date <= r.to_date)
//     }
//
//     pub fn carers_may_leave(&self, early_leave_rules: &[super::early_leave_rules::EarlyLeaveRule]) -> i64 {
//         early_leave_rules.iter()
//             .filter(|r| r.shift_id == self.id)
//             .count() as i64
//     }
//
//     pub fn max_early_leave_mins(&self, early_leave_rules: &[super::early_leave_rules::EarlyLeaveRule]) -> i64 {
//         early_leave_rules.iter()
//             .filter(|r| r.shift_id == self.id)
//             .map(|r| r.max_early_leave_mins as i64)
//             .max()
//             .unwrap_or(0)
//     }
// }
