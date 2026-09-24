pub mod handle;
pub mod route;

use crate::care::list_shift::CareListShift;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareUpdateShiftRule {
    pub id: u64,
    presence_mask: u64,
    pub status: u8,
    shift_type: u8,
    earliest_start: u32,
    latest_start: u32,
    ideal_start: u32,
    permissioned_from: u32,
    permissioned_to: u32,
    duration_mins: i32,
    max_late_mins: i32,
    pub weight: i32,
    pub max_early_leave_min: i32,
    pub staffs_early_leave_count: i32,
    gender: u8,
    pub staffs_required: i32,
    pub reason: [u8; 32],
}

impl CareUpdateShiftRule {
    #[inline(always)]
    pub fn shift_type(&self) -> Option<u8> {
        if (self.presence_mask & CareListShift::MASK_SHIFT_TYPE) != 0 {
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
                self.presence_mask |= CareListShift::MASK_SHIFT_TYPE;
            }
            None => {
                self.shift_type = 0;
                self.presence_mask &= !CareListShift::MASK_SHIFT_TYPE;
            }
        }
    }

    #[inline(always)]
    pub fn earliest_start(&self) -> Option<u32> {
        if (self.presence_mask & CareListShift::MASK_EARLIEST_START) != 0 {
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
                self.presence_mask |= CareListShift::MASK_EARLIEST_START;
            }
            None => {
                self.earliest_start = 0;
                self.presence_mask &= !CareListShift::MASK_EARLIEST_START;
            }
        }
    }

    #[inline(always)]
    pub fn latest_start(&self) -> Option<u32> {
        if (self.presence_mask & CareListShift::MASK_LATEST_START) != 0 {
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
                self.presence_mask |= CareListShift::MASK_LATEST_START;
            }
            None => {
                self.latest_start = 0;
                self.presence_mask &= !CareListShift::MASK_LATEST_START;
            }
        }
    }

    #[inline(always)]
    pub fn ideal_start(&self) -> Option<u32> {
        if (self.presence_mask & CareListShift::MASK_IDEAL_START) != 0 {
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
                self.presence_mask |= CareListShift::MASK_IDEAL_START;
            }
            None => {
                self.ideal_start = 0;
                self.presence_mask &= !CareListShift::MASK_IDEAL_START;
            }
        }
    }

    #[inline(always)]
    pub fn permissioned_from(&self) -> Option<u32> {
        if (self.presence_mask & CareListShift::MASK_PERMISSIONED_FROM) != 0 {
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
                self.presence_mask |= CareListShift::MASK_PERMISSIONED_FROM;
            }
            None => {
                self.permissioned_from = 0;
                self.presence_mask &= !CareListShift::MASK_PERMISSIONED_FROM;
            }
        }
    }

    #[inline(always)]
    pub fn permissioned_to(&self) -> Option<u32> {
        if (self.presence_mask & CareListShift::MASK_PERMISSIONED_TO) != 0 {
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
                self.presence_mask |= CareListShift::MASK_PERMISSIONED_TO;
            }
            None => {
                self.permissioned_to = 0;
                self.presence_mask &= !CareListShift::MASK_PERMISSIONED_TO;
            }
        }
    }

    #[inline(always)]
    pub fn duration_mins(&self) -> Option<i32> {
        if (self.presence_mask & CareListShift::MASK_DURATION_MINS) != 0 {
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
                self.presence_mask |= CareListShift::MASK_DURATION_MINS;
            }
            None => {
                self.duration_mins = 0;
                self.presence_mask &= !CareListShift::MASK_DURATION_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn max_late_mins(&self) -> Option<i32> {
        if (self.presence_mask & CareListShift::MASK_MAX_LATE_MINS) != 0 {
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
                self.presence_mask |= CareListShift::MASK_MAX_LATE_MINS;
            }
            None => {
                self.max_late_mins = 0;
                self.presence_mask &= !CareListShift::MASK_MAX_LATE_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn gender(&self) -> Option<u8> {
        if (self.presence_mask & CareListShift::MASK_GENDER) != 0 {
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
                self.presence_mask |= CareListShift::MASK_GENDER;
            }
            None => {
                self.gender = 0;
                self.presence_mask &= !CareListShift::MASK_GENDER;
            }
        }
    }
}
