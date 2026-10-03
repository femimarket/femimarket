pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UiListInstance {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    /// whose output this is; the only writer of its file
    pub user_id: u64,
    /// the screen it is the output of
    pub screen_id: u64,
    /// the screen's first argument
    pub arg_a: u64,
    /// the HCL text file holding the output
    pub asset_id: u64,
    _pad: [u8; 16],
}
impl UiListInstance {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_SCREEN_ID: u32 = 2;
    pub const FIELD_ARG_A: u32 = 3;
    pub const FIELD_ASSET_ID: u32 = 4;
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
            && Self::passes(ops, Self::FIELD_SCREEN_ID, self.screen_id, wanted.screen_id)
            && Self::passes(ops, Self::FIELD_ARG_A, self.arg_a, wanted.arg_a)
            && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
    }
    pub fn list_instance(&mut self) {}
    pub fn post_list_instance(&mut self) {}
    pub fn put_list_instance(&mut self) {}
    pub fn patch_list_instance_user_id(&mut self) {}
    pub fn patch_list_instance_screen_id(&mut self) {}
    pub fn patch_list_instance_arg_a(&mut self) {}
    pub fn patch_list_instance_asset_id(&mut self) {}
}
pub const KIND_UI_LIST_INSTANCE: u8 = 36;
