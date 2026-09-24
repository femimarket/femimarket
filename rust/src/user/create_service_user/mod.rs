pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserCreateServiceUser {
    pub first_name: [u8; 16],
    pub last_name: [u8; 16],
}
