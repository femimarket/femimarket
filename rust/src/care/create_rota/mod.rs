pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareCreateRota {
    pub note: [u8; 32],
}
