pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListMeta {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub availability: u64,
    pub break_mins: u16,
    pub break_required_after_mins: u16,
    pub transport: u8,
    pub distinct_staff_per_day: u8,
    pub staff_call_per_day: u8,
    pub username: [u8; 12],
    _pad: [u8; 13],
}

impl UserListMeta {
    pub const AVAILABILITY_MONDAY_MORNING: u64 = 1 << 0;
    pub const AVAILABILITY_MONDAY_LUNCH: u64 = 1 << 1;
    pub const AVAILABILITY_MONDAY_TEA: u64 = 1 << 2;
    pub const AVAILABILITY_MONDAY_EVENING: u64 = 1 << 3;
    pub const AVAILABILITY_MONDAY_NIGHT: u64 = 1 << 4;
    pub const AVAILABILITY_TUESDAY_MORNING: u64 = 1 << 5;
    pub const AVAILABILITY_TUESDAY_LUNCH: u64 = 1 << 6;
    pub const AVAILABILITY_TUESDAY_TEA: u64 = 1 << 7;
    pub const AVAILABILITY_TUESDAY_EVENING: u64 = 1 << 8;
    pub const AVAILABILITY_TUESDAY_NIGHT: u64 = 1 << 9;
    pub const AVAILABILITY_WEDNESDAY_MORNING: u64 = 1 << 10;
    pub const AVAILABILITY_WEDNESDAY_LUNCH: u64 = 1 << 11;
    pub const AVAILABILITY_WEDNESDAY_TEA: u64 = 1 << 12;
    pub const AVAILABILITY_WEDNESDAY_EVENING: u64 = 1 << 13;
    pub const AVAILABILITY_WEDNESDAY_NIGHT: u64 = 1 << 14;
    pub const AVAILABILITY_THURSDAY_MORNING: u64 = 1 << 15;
    pub const AVAILABILITY_THURSDAY_LUNCH: u64 = 1 << 16;
    pub const AVAILABILITY_THURSDAY_TEA: u64 = 1 << 17;
    pub const AVAILABILITY_THURSDAY_EVENING: u64 = 1 << 18;
    pub const AVAILABILITY_THURSDAY_NIGHT: u64 = 1 << 19;
    pub const AVAILABILITY_FRIDAY_MORNING: u64 = 1 << 20;
    pub const AVAILABILITY_FRIDAY_LUNCH: u64 = 1 << 21;
    pub const AVAILABILITY_FRIDAY_TEA: u64 = 1 << 22;
    pub const AVAILABILITY_FRIDAY_EVENING: u64 = 1 << 23;
    pub const AVAILABILITY_FRIDAY_NIGHT: u64 = 1 << 24;
    pub const AVAILABILITY_SATURDAY_MORNING: u64 = 1 << 25;
    pub const AVAILABILITY_SATURDAY_LUNCH: u64 = 1 << 26;
    pub const AVAILABILITY_SATURDAY_TEA: u64 = 1 << 27;
    pub const AVAILABILITY_SATURDAY_EVENING: u64 = 1 << 28;
    pub const AVAILABILITY_SATURDAY_NIGHT: u64 = 1 << 29;
    pub const AVAILABILITY_SUNDAY_MORNING: u64 = 1 << 30;
    pub const AVAILABILITY_SUNDAY_LUNCH: u64 = 1 << 31;
    pub const AVAILABILITY_SUNDAY_TEA: u64 = 1 << 32;
    pub const AVAILABILITY_SUNDAY_EVENING: u64 = 1 << 33;
    pub const AVAILABILITY_SUNDAY_NIGHT: u64 = 1 << 34;

    pub const AVAILABILITY_MONDAY: u64 = 0x1F << 0;
    pub const AVAILABILITY_TUESDAY: u64 = 0x1F << 5;
    pub const AVAILABILITY_WEDNESDAY: u64 = 0x1F << 10;
    pub const AVAILABILITY_THURSDAY: u64 = 0x1F << 15;
    pub const AVAILABILITY_FRIDAY: u64 = 0x1F << 20;
    pub const AVAILABILITY_SATURDAY: u64 = 0x1F << 25;
    pub const AVAILABILITY_SUNDAY: u64 = 0x1F << 30;

    pub const TRANSPORT_PUBLIC: u8 = 0;
}

pub const KIND_USER_LIST_META: u8 = 22;
