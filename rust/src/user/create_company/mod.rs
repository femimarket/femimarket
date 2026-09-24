pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserCreateCompany {
    pub first_name: [u8; 16],
    pub reason: [u8; 32],
}
