pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListMyRotaShift {
    pub id: u64,
    pub service_user_id: u64,
    pub parent_id: u64,
    pub staff1_id: u64,
    pub staff2_id: u64,
    pub shift_id: u64,
    _pad: [u8; 16],
}
