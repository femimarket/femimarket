pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareListAssignedTo {
    pub id: u64,
    pub kind: u8,
    pub rota_id: u64,
    pub staff_id: u64,
    pub shift_id: u64,
    pub start_time: u32,
    pub end_time: u32,
    pub status: u8,
}

impl CareListAssignedTo {
    pub const STATUS_FALSE: u8 = 0;
    pub const STATUS_TRUE: u8 = 1;
}

pub const KIND_CARE_LIST_ASSIGNED_TO: u8 = 4;
