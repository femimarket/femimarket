pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListRota {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub second3: u8,
    pub note: [u8; 32],
    _pad: [u8; 7],
}

pub const KIND_CARE_LIST_ROTA: u8 = 2;
