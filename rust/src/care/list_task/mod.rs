pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListTask {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub slot_id: u64,
    pub task_type: u8,
    _pad: [u8; 31],
}
impl CareListTask {
    pub const TASK_TYPE_CETRIZINE_10MG_TABS: u8 = 0;
    pub const TASK_TYPE_THIAMINE_100MG: u8 = 1;
    pub const TASK_TYPE_LANSOPRAZOLE_30MG: u8 = 2;
    pub const TASK_TYPE_CODYDRAMOL: u8 = 3;
    pub const TASK_TYPE_LAMOTRIGINE: u8 = 4;
    pub const TASK_TYPE_VALACICLOVIR_500MG: u8 = 5;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_SLOT_ID: u32 = 2;
    pub const FIELD_TASK_TYPE: u32 = 3;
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
            && Self::passes(ops, Self::FIELD_SLOT_ID, self.slot_id, wanted.slot_id)
            && Self::passes(ops, Self::FIELD_TASK_TYPE, self.task_type, wanted.task_type)
    }
    pub fn list_task(&mut self) {}
    pub fn post_list_task(&mut self) {}
    pub fn put_list_task(&mut self) {}
    pub fn patch_list_task_user_id(&mut self) {}
    pub fn patch_list_task_slot_id(&mut self) {}
    pub fn patch_list_task_task_type(&mut self) {}
}
pub const KIND_CARE_LIST_TASK: u8 = 30;
