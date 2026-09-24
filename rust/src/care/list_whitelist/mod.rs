pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareListWhitelist {
    pub id: u64,
    pub kind: u8,
    pub staff_id: u64,
    pub b_id: u64,
    pub b_kind: u8,
    pub reason: [u8; 32],
    pub created_by: u64,
    pub updated_by: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl CareListWhitelist {
    pub const B_KIND_SHIFT: u8 = 0;
    pub const B_KIND_STAFF: u8 = 1;
}

pub const KIND_CARE_LIST_WHITELIST: u8 = 3;
