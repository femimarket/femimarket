pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListRota {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub second3: u8,
    pub day_from_280926: u16,
    _pad: [u8; 36],
}
impl CareListRota {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_SECOND3: u32 = 2;
    pub const FIELD_DAY_FROM_280926: u32 = 3;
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
            && Self::passes(ops, Self::FIELD_SECOND3, self.second3, wanted.second3)
            && Self::passes(
                ops,
                Self::FIELD_DAY_FROM_280926,
                self.day_from_280926,
                wanted.day_from_280926,
            )
    }
    pub fn list_rota(&mut self) {}
    pub fn post_list_rota(&mut self) {}
    pub fn put_list_rota(&mut self) {}
    pub fn patch_list_rota_user_id(&mut self) {}
    pub fn patch_list_rota_second3(&mut self) {}
    pub fn patch_list_rota_day_from_280926(&mut self) {}
}
pub const KIND_CARE_LIST_ROTA: u8 = 2;
