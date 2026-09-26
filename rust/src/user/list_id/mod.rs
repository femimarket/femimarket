pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListId {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_type: u8,
    _pad: [u8; 47],
}

impl UserListId {
    pub const USER_TYPE_SERVICE_USER: u8 = 0;
    pub const USER_TYPE_STAFF: u8 = 1;
    pub const USER_TYPE_CANDIDATE: u8 = 2;
    pub const USER_TYPE_MANAGEMENT: u8 = 3;
    pub const USER_TYPE_COMPANY: u8 = 4;
}

pub const KIND_USER_LIST_ID: u8 = 18;
