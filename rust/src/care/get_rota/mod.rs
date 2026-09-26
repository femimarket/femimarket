pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareGetRota {
    pub id: u64,
    pub user_id: u64,
    pub assigned_to_id: u64,
    pub shift_id: u64,
    _pad: [u8; 32],
}
