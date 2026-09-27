pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListSlot {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub start_time: u16,
    pub end_time: u16,
    pub duration_mins: u16,
    pub earliest_start: u16,
    pub latest_start: u16,
    pub ideal_start: u16,
    pub permissioned_from: u16,
    pub permissioned_to: u16,
    pub weight: u8,
    pub max_late_mins: u8,
    pub max_early_leave_min: u8,
    pub staffs_early_leave_count: u8,
    pub staffs_required: u8,
    pub availability: u8,
    pub slot_type: u8,
    pub gender: u8,
    _pad: [u8; 16],
}
impl CareListSlot {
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
    pub const AVAILABILITY_NOT_AVAILABLE: u8 = 35;
    pub const MASK_AVAILABILITY_NOT_AVAILABLE: u8 = 0x80;
    pub const SLOT_TYPE_BREAKFAST30: u8 = 0;
    pub const SLOT_TYPE_BREAKFAST45: u8 = 1;
    pub const SLOT_TYPE_BREAKFAST60: u8 = 2;
    pub const SLOT_TYPE_LUNCH30: u8 = 3;
    pub const SLOT_TYPE_LUNCH45: u8 = 4;
    pub const SLOT_TYPE_LUNCH60: u8 = 5;
    pub const SLOT_TYPE_TEA30: u8 = 6;
    pub const SLOT_TYPE_TEA45: u8 = 7;
    pub const SLOT_TYPE_TEA60: u8 = 8;
    pub const SLOT_TYPE_BEDTIME30: u8 = 9;
    pub const SLOT_TYPE_BEDTIME45: u8 = 10;
    pub const SLOT_TYPE_BEDTIME60: u8 = 11;
    pub const SLOT_TYPE_LONG_HOURS: u8 = 12;
    pub const SLOT_TYPE_WAKING_NIGHT: u8 = 13;
    pub const SLOT_TYPE_LIVE_IN: u8 = 14;
    pub const GENDER_FEMALE: u8 = 0;
    pub const GENDER_MALE: u8 = 1;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_START_TIME: u32 = 2;
    pub const FIELD_END_TIME: u32 = 3;
    pub const FIELD_DURATION_MINS: u32 = 4;
    pub const FIELD_EARLIEST_START: u32 = 5;
    pub const FIELD_LATEST_START: u32 = 6;
    pub const FIELD_IDEAL_START: u32 = 7;
    pub const FIELD_PERMISSIONED_FROM: u32 = 8;
    pub const FIELD_PERMISSIONED_TO: u32 = 9;
    pub const FIELD_WEIGHT: u32 = 10;
    pub const FIELD_MAX_LATE_MINS: u32 = 11;
    pub const FIELD_MAX_EARLY_LEAVE_MIN: u32 = 12;
    pub const FIELD_STAFFS_EARLY_LEAVE_COUNT: u32 = 13;
    pub const FIELD_STAFFS_REQUIRED: u32 = 14;
    pub const FIELD_AVAILABILITY: u32 = 15;
    pub const FIELD_SLOT_TYPE: u32 = 16;
    pub const FIELD_GENDER: u32 = 17;
    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            Self::OP_GT => actual > wanted,
            Self::OP_GTE => actual >= wanted,
            Self::OP_LT => actual < wanted,
            Self::OP_LTE => actual <= wanted,
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
            && Self::passes(
                ops,
                Self::FIELD_START_TIME,
                self.start_time,
                wanted.start_time,
            ) && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
            && Self::passes(
                ops,
                Self::FIELD_DURATION_MINS,
                self.duration_mins,
                wanted.duration_mins,
            )
            && Self::passes(
                ops,
                Self::FIELD_EARLIEST_START,
                self.earliest_start,
                wanted.earliest_start,
            )
            && Self::passes(
                ops,
                Self::FIELD_LATEST_START,
                self.latest_start,
                wanted.latest_start,
            )
            && Self::passes(
                ops,
                Self::FIELD_IDEAL_START,
                self.ideal_start,
                wanted.ideal_start,
            )
            && Self::passes(
                ops,
                Self::FIELD_PERMISSIONED_FROM,
                self.permissioned_from,
                wanted.permissioned_from,
            )
            && Self::passes(
                ops,
                Self::FIELD_PERMISSIONED_TO,
                self.permissioned_to,
                wanted.permissioned_to,
            ) && Self::passes(ops, Self::FIELD_WEIGHT, self.weight, wanted.weight)
            && Self::passes(
                ops,
                Self::FIELD_MAX_LATE_MINS,
                self.max_late_mins,
                wanted.max_late_mins,
            )
            && Self::passes(
                ops,
                Self::FIELD_MAX_EARLY_LEAVE_MIN,
                self.max_early_leave_min,
                wanted.max_early_leave_min,
            )
            && Self::passes(
                ops,
                Self::FIELD_STAFFS_EARLY_LEAVE_COUNT,
                self.staffs_early_leave_count,
                wanted.staffs_early_leave_count,
            )
            && Self::passes(
                ops,
                Self::FIELD_STAFFS_REQUIRED,
                self.staffs_required,
                wanted.staffs_required,
            )
            && Self::passes(
                ops,
                Self::FIELD_AVAILABILITY,
                self.availability,
                wanted.availability,
            )
            && Self::passes(ops, Self::FIELD_SLOT_TYPE, self.slot_type, wanted.slot_type)
            && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
    }
    pub fn list_slot(&mut self) {}
    pub fn get_list_slot(&mut self) {}
    pub fn post_list_slot(&mut self) {}
    pub fn put_list_slot(&mut self) {}
    pub fn patch_list_slot_user_id(&mut self) {}
    pub fn patch_list_slot_start_time(&mut self) {}
    pub fn patch_list_slot_end_time(&mut self) {}
    pub fn patch_list_slot_duration_mins(&mut self) {}
    pub fn patch_list_slot_earliest_start(&mut self) {}
    pub fn patch_list_slot_latest_start(&mut self) {}
    pub fn patch_list_slot_ideal_start(&mut self) {}
    pub fn patch_list_slot_permissioned_from(&mut self) {}
    pub fn patch_list_slot_permissioned_to(&mut self) {}
    pub fn patch_list_slot_weight(&mut self) {}
    pub fn patch_list_slot_max_late_mins(&mut self) {}
    pub fn patch_list_slot_max_early_leave_min(&mut self) {}
    pub fn patch_list_slot_staffs_early_leave_count(&mut self) {}
    pub fn patch_list_slot_staffs_required(&mut self) {}
    pub fn patch_list_slot_availability(&mut self) {}
    pub fn patch_list_slot_slot_type(&mut self) {}
    pub fn patch_list_slot_gender(&mut self) {}
}
pub const KIND_CARE_LIST_SLOT: u8 = 1;
