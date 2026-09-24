pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareListHoliday {
    pub id: u64,
    pub kind: u8,
    pub staff_id: u64,
    pub availability: u8,
    pub is_on: u8,
    pub reason: [u8; 32],
    pub created_by: u64,
    pub updated_by: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl CareListHoliday {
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
}

pub const KIND_CARE_LIST_HOLIDAY: u8 = 10;
