pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareUpdateShiftStatus {
    pub id: u64,
    pub status: u8,
    pub reason: [u8; 32],
}
