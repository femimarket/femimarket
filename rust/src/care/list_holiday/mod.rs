pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListHoliday {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub staff_id: u64,
    pub availability: u8,
    pub is_on: u8,
    pub reason: [u8; 32],
    _pad: [u8; 6],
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
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const OP_STARTS_WITH: u8 = 6;
    pub const OP_CONTAINS: u8 = 7;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_STAFF_ID: u32 = 1;
    pub const FIELD_AVAILABILITY: u32 = 2;
    pub const FIELD_IS_ON: u32 = 3;
    pub const FIELD_REASON: u32 = 4;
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
    pub fn passes_text<const N: usize>(
        ops: u64,
        field: u32,
        actual: &[u8; N],
        wanted: &[u8; N],
    ) -> bool {
        let actual_len = match actual.iter().position(|byte| *byte == 0) {
            Some(len) => len,
            None => N,
        };
        let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
            Some(len) => len,
            None => N,
        };
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            Self::OP_STARTS_WITH => {
                actual[..actual_len].starts_with(&wanted[..wanted_len])
            }
            Self::OP_CONTAINS => {
                wanted_len == 0
                    || actual[..actual_len]
                        .windows(wanted_len)
                        .any(|window| window == &wanted[..wanted_len])
            }
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
            && Self::passes(
                ops,
                Self::FIELD_AVAILABILITY,
                self.availability,
                wanted.availability,
            ) && Self::passes(ops, Self::FIELD_IS_ON, self.is_on, wanted.is_on)
            && Self::passes_text(ops, Self::FIELD_REASON, &self.reason, &wanted.reason)
    }
    pub fn list_holiday(&mut self) {}
    pub fn post_list_holiday(&mut self) {}
    pub fn put_list_holiday(&mut self) {}
    pub fn patch_list_holiday_staff_id(&mut self) {}
    pub fn patch_list_holiday_availability(&mut self) {}
    pub fn patch_list_holiday_is_on(&mut self) {}
    pub fn patch_list_holiday_reason(&mut self) {}
}
pub const KIND_CARE_LIST_HOLIDAY: u8 = 10;
