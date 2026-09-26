pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListPersonal {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub date_of_birth: u8,
    pub gender: u8,
    pub first_name: [u8; 12],
    pub last_name: [u8; 12],
    _pad: [u8; 14],
}

impl UserListPersonal {
    pub const GENDER_FEMALE: u8 = 0;
    pub const GENDER_MALE: u8 = 1;
}

pub const KIND_USER_LIST_PERSONAL: u8 = 20;
