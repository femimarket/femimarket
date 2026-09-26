pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserListProbe {
    pub id: u64,
    pub kind: u8,
}

pub const KIND_USER_LIST_PROBE: u8 = 99;
