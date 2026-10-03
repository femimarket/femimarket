pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserGetName1000Dto {
    _pad: [u8; 64],
}
impl UserGetName1000Dto {
    pub const MAX_IDS: usize = 1000;
}
