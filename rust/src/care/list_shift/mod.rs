pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListShift {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub rota_id: u64,
    pub staff_id: u64,
    pub slot_id: u64,
    pub start_time: u32,
    pub end_time: u32,
    pub status: u8,
    _pad: [u8; 15],
}
impl CareListShift {
    pub const STATUS_FALSE: u8 = 0;
    pub const STATUS_TRUE: u8 = 1;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_ROTA_ID: u32 = 1;
    pub const FIELD_STAFF_ID: u32 = 2;
    pub const FIELD_SLOT_ID: u32 = 3;
    pub const FIELD_START_TIME: u32 = 4;
    pub const FIELD_END_TIME: u32 = 5;
    pub const FIELD_STATUS: u32 = 6;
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
            && Self::passes(ops, Self::FIELD_ROTA_ID, self.rota_id, wanted.rota_id)
            && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
            && Self::passes(ops, Self::FIELD_SLOT_ID, self.slot_id, wanted.slot_id)
            && Self::passes(
                ops,
                Self::FIELD_START_TIME,
                self.start_time,
                wanted.start_time,
            ) && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
            && Self::passes(ops, Self::FIELD_STATUS, self.status, wanted.status)
    }
    pub fn list_shift(&mut self) {}
    pub fn get_list_shift(&mut self) {}
    pub fn post_list_shift(&mut self) {}
    pub fn put_list_shift(&mut self) {}
    pub fn patch_list_shift_rota_id(&mut self) {}
    pub fn patch_list_shift_staff_id(&mut self) {}
    pub fn patch_list_shift_slot_id(&mut self) {}
    pub fn patch_list_shift_start_time(&mut self) {}
    pub fn patch_list_shift_end_time(&mut self) {}
    pub fn patch_list_shift_status(&mut self) {}
}
pub const KIND_CARE_LIST_SHIFT: u8 = 4;
