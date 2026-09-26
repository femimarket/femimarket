pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareGetAssignedTo {
    pub assigned_to_id: u64,
    _pad: [u8; 56],
}
