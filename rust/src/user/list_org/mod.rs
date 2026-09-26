pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListOrg {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub name: [u8; 48],
}

pub const KIND_USER_LIST_ORG: u8 = 17;
