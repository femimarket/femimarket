pub mod get_my_rota;
pub mod get_rota;
pub mod get_shift;
pub mod list_nearby_shifts;
pub mod list_service_user_shifts;
pub mod list_shifts;
pub mod route;
pub mod update_rule;
pub mod update_status;

use chrono::Timelike;
use mysql_async::prelude::{FromRow, FromValue};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Shift {
    pub id: u64,
    presence_mask: u64,
    pub service_user_id: u64,
    pub company_id: u64,
    pub availability: u8,
    shift_type: u8,
    earliest_start: u32,
    latest_start: u32,
    ideal_start: u32,
    permissioned_from: u32,
    permissioned_to: u32,
    duration_mins: i32,
    max_late_mins: i32,
    start_time: u32,
    end_time: u32,
    pub weight: i32,
    pub max_early_leave_min: i32,
    pub staffs_early_leave_count: i32,
    gender: u8,
    staff1_id: u64,
    staff2_id: u64,
    pub staffs_required: i32,
    pub status: u8,
    pub reason: [u8; 32],
    pub created_by: u64,
    pub updated_by: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Shift {
    pub const AVAILABILITY_MONDAY_MORNING: u8 = 0;
    pub const AVAILABILITY_MONDAY_LUNCH: u8 = 1;
    pub const AVAILABILITY_MONDAY_TEA: u8 = 2;
    pub const AVAILABILITY_MONDAY_EVENING: u8 = 3;
    pub const AVAILABILITY_MONDAY_NIGHT: u8 = 4;
    pub const AVAILABILITY_TUESDAY_MORNING: u8 = 5;
    pub const AVAILABILITY_TUESDAY_LUNCH: u8 = 6;
    pub const AVAILABILITY_TUESDAY_TEA: u8 = 7;
    pub const AVAILABILITY_TUESDAY_EVENING: u8 = 8;
    pub const AVAILABILITY_TUESDAY_NIGHT: u8 = 9;
    pub const AVAILABILITY_WEDNESDAY_MORNING: u8 = 10;
    pub const AVAILABILITY_WEDNESDAY_LUNCH: u8 = 11;
    pub const AVAILABILITY_WEDNESDAY_TEA: u8 = 12;
    pub const AVAILABILITY_WEDNESDAY_EVENING: u8 = 13;
    pub const AVAILABILITY_WEDNESDAY_NIGHT: u8 = 14;
    pub const AVAILABILITY_THURSDAY_MORNING: u8 = 15;
    pub const AVAILABILITY_THURSDAY_LUNCH: u8 = 16;
    pub const AVAILABILITY_THURSDAY_TEA: u8 = 17;
    pub const AVAILABILITY_THURSDAY_EVENING: u8 = 18;
    pub const AVAILABILITY_THURSDAY_NIGHT: u8 = 19;
    pub const AVAILABILITY_FRIDAY_MORNING: u8 = 20;
    pub const AVAILABILITY_FRIDAY_LUNCH: u8 = 21;
    pub const AVAILABILITY_FRIDAY_TEA: u8 = 22;
    pub const AVAILABILITY_FRIDAY_EVENING: u8 = 23;
    pub const AVAILABILITY_FRIDAY_NIGHT: u8 = 24;
    pub const AVAILABILITY_SATURDAY_MORNING: u8 = 25;
    pub const AVAILABILITY_SATURDAY_LUNCH: u8 = 26;
    pub const AVAILABILITY_SATURDAY_TEA: u8 = 27;
    pub const AVAILABILITY_SATURDAY_EVENING: u8 = 28;
    pub const AVAILABILITY_SATURDAY_NIGHT: u8 = 29;
    pub const AVAILABILITY_SUNDAY_MORNING: u8 = 30;
    pub const AVAILABILITY_SUNDAY_LUNCH: u8 = 31;
    pub const AVAILABILITY_SUNDAY_TEA: u8 = 32;
    pub const AVAILABILITY_SUNDAY_EVENING: u8 = 33;
    pub const AVAILABILITY_SUNDAY_NIGHT: u8 = 34;

    pub const SHIFT_TYPE_BREAKFAST30: u8 = 0;
    pub const SHIFT_TYPE_BREAKFAST45: u8 = 1;
    pub const SHIFT_TYPE_BREAKFAST60: u8 = 2;
    pub const SHIFT_TYPE_LUNCH30: u8 = 3;
    pub const SHIFT_TYPE_LUNCH45: u8 = 4;
    pub const SHIFT_TYPE_LUNCH60: u8 = 5;
    pub const SHIFT_TYPE_TEA30: u8 = 6;
    pub const SHIFT_TYPE_TEA45: u8 = 7;
    pub const SHIFT_TYPE_TEA60: u8 = 8;
    pub const SHIFT_TYPE_BEDTIME30: u8 = 9;
    pub const SHIFT_TYPE_BEDTIME45: u8 = 10;
    pub const SHIFT_TYPE_BEDTIME60: u8 = 11;
    pub const SHIFT_TYPE_LONG_HOURS: u8 = 12;
    pub const SHIFT_TYPE_WAKING_NIGHT: u8 = 13;
    pub const SHIFT_TYPE_LIVE_IN: u8 = 14;

    pub const GENDER_FEMALE: u8 = 0;
    pub const GENDER_MALE: u8 = 1;

    pub const STATUS_FALSE: u8 = 0;
    pub const STATUS_TRUE: u8 = 1;

    pub const MASK_SHIFT_TYPE: u64 = 1 << 0;
    pub const MASK_EARLIEST_START: u64 = 1 << 1;
    pub const MASK_LATEST_START: u64 = 1 << 2;
    pub const MASK_IDEAL_START: u64 = 1 << 3;
    pub const MASK_PERMISSIONED_FROM: u64 = 1 << 4;
    pub const MASK_PERMISSIONED_TO: u64 = 1 << 5;
    pub const MASK_DURATION_MINS: u64 = 1 << 6;
    pub const MASK_MAX_LATE_MINS: u64 = 1 << 7;
    pub const MASK_START_TIME: u64 = 1 << 8;
    pub const MASK_END_TIME: u64 = 1 << 9;
    pub const MASK_GENDER: u64 = 1 << 10;
    pub const MASK_STAFF1_ID: u64 = 1 << 11;
    pub const MASK_STAFF2_ID: u64 = 1 << 12;

    #[inline(always)]
    pub fn shift_type(&self) -> Option<u8> {
        if (self.presence_mask & Self::MASK_SHIFT_TYPE) != 0 {
            Some(self.shift_type)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_shift_type(&mut self, shift_type: Option<u8>) {
        match shift_type {
            Some(value) => {
                self.shift_type = value;
                self.presence_mask |= Self::MASK_SHIFT_TYPE;
            }
            None => {
                self.shift_type = 0;
                self.presence_mask &= !Self::MASK_SHIFT_TYPE;
            }
        }
    }

    #[inline(always)]
    pub fn earliest_start(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_EARLIEST_START) != 0 {
            Some(self.earliest_start)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_earliest_start(&mut self, earliest_start: Option<u32>) {
        match earliest_start {
            Some(value) => {
                self.earliest_start = value;
                self.presence_mask |= Self::MASK_EARLIEST_START;
            }
            None => {
                self.earliest_start = 0;
                self.presence_mask &= !Self::MASK_EARLIEST_START;
            }
        }
    }

    #[inline(always)]
    pub fn latest_start(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_LATEST_START) != 0 {
            Some(self.latest_start)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_latest_start(&mut self, latest_start: Option<u32>) {
        match latest_start {
            Some(value) => {
                self.latest_start = value;
                self.presence_mask |= Self::MASK_LATEST_START;
            }
            None => {
                self.latest_start = 0;
                self.presence_mask &= !Self::MASK_LATEST_START;
            }
        }
    }

    #[inline(always)]
    pub fn ideal_start(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_IDEAL_START) != 0 {
            Some(self.ideal_start)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_ideal_start(&mut self, ideal_start: Option<u32>) {
        match ideal_start {
            Some(value) => {
                self.ideal_start = value;
                self.presence_mask |= Self::MASK_IDEAL_START;
            }
            None => {
                self.ideal_start = 0;
                self.presence_mask &= !Self::MASK_IDEAL_START;
            }
        }
    }

    #[inline(always)]
    pub fn permissioned_from(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_PERMISSIONED_FROM) != 0 {
            Some(self.permissioned_from)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_permissioned_from(&mut self, permissioned_from: Option<u32>) {
        match permissioned_from {
            Some(value) => {
                self.permissioned_from = value;
                self.presence_mask |= Self::MASK_PERMISSIONED_FROM;
            }
            None => {
                self.permissioned_from = 0;
                self.presence_mask &= !Self::MASK_PERMISSIONED_FROM;
            }
        }
    }

    #[inline(always)]
    pub fn permissioned_to(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_PERMISSIONED_TO) != 0 {
            Some(self.permissioned_to)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_permissioned_to(&mut self, permissioned_to: Option<u32>) {
        match permissioned_to {
            Some(value) => {
                self.permissioned_to = value;
                self.presence_mask |= Self::MASK_PERMISSIONED_TO;
            }
            None => {
                self.permissioned_to = 0;
                self.presence_mask &= !Self::MASK_PERMISSIONED_TO;
            }
        }
    }

    #[inline(always)]
    pub fn duration_mins(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_DURATION_MINS) != 0 {
            Some(self.duration_mins)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_duration_mins(&mut self, duration_mins: Option<i32>) {
        match duration_mins {
            Some(value) => {
                self.duration_mins = value;
                self.presence_mask |= Self::MASK_DURATION_MINS;
            }
            None => {
                self.duration_mins = 0;
                self.presence_mask &= !Self::MASK_DURATION_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn max_late_mins(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_MAX_LATE_MINS) != 0 {
            Some(self.max_late_mins)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_max_late_mins(&mut self, max_late_mins: Option<i32>) {
        match max_late_mins {
            Some(value) => {
                self.max_late_mins = value;
                self.presence_mask |= Self::MASK_MAX_LATE_MINS;
            }
            None => {
                self.max_late_mins = 0;
                self.presence_mask &= !Self::MASK_MAX_LATE_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn start_time(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_START_TIME) != 0 {
            Some(self.start_time)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_start_time(&mut self, start_time: Option<u32>) {
        match start_time {
            Some(value) => {
                self.start_time = value;
                self.presence_mask |= Self::MASK_START_TIME;
            }
            None => {
                self.start_time = 0;
                self.presence_mask &= !Self::MASK_START_TIME;
            }
        }
    }

    #[inline(always)]
    pub fn end_time(&self) -> Option<u32> {
        if (self.presence_mask & Self::MASK_END_TIME) != 0 {
            Some(self.end_time)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_end_time(&mut self, end_time: Option<u32>) {
        match end_time {
            Some(value) => {
                self.end_time = value;
                self.presence_mask |= Self::MASK_END_TIME;
            }
            None => {
                self.end_time = 0;
                self.presence_mask &= !Self::MASK_END_TIME;
            }
        }
    }

    #[inline(always)]
    pub fn gender(&self) -> Option<u8> {
        if (self.presence_mask & Self::MASK_GENDER) != 0 {
            Some(self.gender)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_gender(&mut self, gender: Option<u8>) {
        match gender {
            Some(value) => {
                self.gender = value;
                self.presence_mask |= Self::MASK_GENDER;
            }
            None => {
                self.gender = 0;
                self.presence_mask &= !Self::MASK_GENDER;
            }
        }
    }

    #[inline(always)]
    pub fn staff1_id(&self) -> Option<u64> {
        if (self.presence_mask & Self::MASK_STAFF1_ID) != 0 {
            Some(self.staff1_id)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_staff1_id(&mut self, staff1_id: Option<u64>) {
        match staff1_id {
            Some(value) => {
                self.staff1_id = value;
                self.presence_mask |= Self::MASK_STAFF1_ID;
            }
            None => {
                self.staff1_id = 0;
                self.presence_mask &= !Self::MASK_STAFF1_ID;
            }
        }
    }

    #[inline(always)]
    pub fn staff2_id(&self) -> Option<u64> {
        if (self.presence_mask & Self::MASK_STAFF2_ID) != 0 {
            Some(self.staff2_id)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_staff2_id(&mut self, staff2_id: Option<u64>) {
        match staff2_id {
            Some(value) => {
                self.staff2_id = value;
                self.presence_mask |= Self::MASK_STAFF2_ID;
            }
            None => {
                self.staff2_id = 0;
                self.presence_mask &= !Self::MASK_STAFF2_ID;
            }
        }
    }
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
