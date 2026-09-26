pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListOrgLink {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub org_id: u64,
    pub b_id: u64,
    pub b_kind: u8,
    _pad: [u8; 31],
}

impl UserListOrgLink {
    pub const B_KIND_USER: u8 = 0;
    pub const B_KIND_SHIFT: u8 = 1;
    pub const B_KIND_WHITELIST: u8 = 2;
    pub const B_KIND_ROTA: u8 = 3;
}

pub const KIND_USER_LIST_ORG_LINK: u8 = 19;
