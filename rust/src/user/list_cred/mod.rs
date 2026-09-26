pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListCred {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub password: [u8; 32],
    _pad: [u8; 8],
}

pub const KIND_USER_LIST_CRED: u8 = 21;
