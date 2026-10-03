pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct ChatListPost {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    /// what the chat is for: clock in, clock out or the rota app
    pub post_type: u8,
    _post_type_pad: [u8; 7],
    /// when the post was posted, UTC milliseconds; the server sets it on create
    pub timestamp: u64,
    _pad: [u8; 24],
}
impl ChatListPost {
    pub const POST_TYPE_CLOCK_IN: u8 = 0;
    pub const POST_TYPE_CLOCK_OUT: u8 = 1;
    pub const POST_TYPE_ROTA: u8 = 2;
    pub const POST_TYPE_STAFF: u8 = 3;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_POST_TYPE: u32 = 2;
    pub const FIELD_TIMESTAMP: u32 = 3;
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
            && Self::passes(ops, Self::FIELD_POST_TYPE, self.post_type, wanted.post_type)
            && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
    }
    pub fn list_post(&mut self) {}
    pub fn post_list_post(&mut self) {}
    pub fn put_list_post(&mut self) {}
    pub fn patch_list_post_user_id(&mut self) {}
    pub fn patch_list_post_post_type(&mut self) {}
    pub fn patch_list_post_timestamp(&mut self) {}
}
pub const KIND_CHAT_LIST_POST: u8 = 5;
