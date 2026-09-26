pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListAddress {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub address1: [u8; 12],
    pub address2: [u8; 10],
    pub town: [u8; 8],
    pub postcode: [u8; 8],
    pub country: [u8; 2],
}

pub const KIND_USER_LIST_ADDRESS: u8 = 23;
