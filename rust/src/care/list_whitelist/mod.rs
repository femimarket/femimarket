pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListWhitelist {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub staff_id: u64,
    pub b_id: u64,
    pub b_kind: u8,
    _pad: [u8; 31],
}

impl CareListWhitelist {
    pub const B_KIND_SHIFT: u8 = 0;
    pub const B_KIND_STAFF: u8 = 1;
}

pub const KIND_CARE_LIST_WHITELIST: u8 = 3;
