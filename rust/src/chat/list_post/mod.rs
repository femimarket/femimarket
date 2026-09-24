pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ChatListPost {
    pub id: u64,
    pub kind: u8,
    pub user_id: u64,
    pub body: [u8; 1120],
    pub created_at: i64,
    pub updated_at: i64,
}

pub const KIND_CHAT_LIST_POST: u8 = 5;
