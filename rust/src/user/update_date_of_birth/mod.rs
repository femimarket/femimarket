pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserUpdateDateOfBirth {
    pub id: u64,
    pub date_of_birth: i32,
    pub reason: [u8; 32],
}
