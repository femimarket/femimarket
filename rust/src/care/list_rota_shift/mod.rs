pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListRotaShift {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub rota_id: u64,
    pub staff_id: u64,
    pub shift_id: u64,
    pub start_time: u32,
    pub end_time: u32,
    pub status: u8,
    _pad: [u8; 15],
}

impl CareListRotaShift {
    pub const STATUS_FALSE: u8 = 0;
    pub const STATUS_TRUE: u8 = 1;
}

pub const KIND_CARE_LIST_ROTA_SHIFT: u8 = 4;
