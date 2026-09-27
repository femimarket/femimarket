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
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const OP_STARTS_WITH: u8 = 6;
    pub const OP_CONTAINS: u8 = 7;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_AVAILABILITY: u32 = 2;
    pub const FIELD_BREAK_MINS: u32 = 3;
    pub const FIELD_BREAK_REQUIRED_AFTER_MINS: u32 = 4;
    pub const FIELD_TRANSPORT: u32 = 5;
    pub const FIELD_DISTINCT_STAFF_PER_DAY: u32 = 6;
    pub const FIELD_STAFF_CALL_PER_DAY: u32 = 7;
    pub const FIELD_USERNAME: u32 = 8;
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
            && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
            && Self::passes(
                ops,
                Self::FIELD_AVAILABILITY,
                self.availability,
                wanted.availability,
            )
            && Self::passes(
                ops,
                Self::FIELD_BREAK_MINS,
                self.break_mins,
                wanted.break_mins,
            )
            && Self::passes(
                ops,
                Self::FIELD_BREAK_REQUIRED_AFTER_MINS,
                self.break_required_after_mins,
                wanted.break_required_after_mins,
            )
            && Self::passes(ops, Self::FIELD_TRANSPORT, self.transport, wanted.transport)
            && Self::passes(
                ops,
                Self::FIELD_DISTINCT_STAFF_PER_DAY,
                self.distinct_staff_per_day,
                wanted.distinct_staff_per_day,
            )
            && Self::passes(
                ops,
                Self::FIELD_STAFF_CALL_PER_DAY,
                self.staff_call_per_day,
                wanted.staff_call_per_day,
            )
            && Self::passes_text(
                ops,
                Self::FIELD_USERNAME,
                &self.username,
                &wanted.username,
            )
    }
    pub fn list_meta(&mut self) {}
    pub fn post_list_meta(&mut self) {}
    pub fn put_list_meta(&mut self) {}
    pub fn patch_list_meta_user_id(&mut self) {}
    pub fn patch_list_meta_availability(&mut self) {}
    pub fn patch_list_meta_break_mins(&mut self) {}
    pub fn patch_list_meta_break_required_after_mins(&mut self) {}
    pub fn patch_list_meta_transport(&mut self) {}
    pub fn patch_list_meta_distinct_staff_per_day(&mut self) {}
    pub fn patch_list_meta_staff_call_per_day(&mut self) {}
    pub fn patch_list_meta_username(&mut self) {}
}
pub const KIND_USER_LIST_META: u8 = 22;
