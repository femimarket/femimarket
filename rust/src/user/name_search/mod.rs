pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserNameSearchDto {
    _pad: [u8; 64],
}
impl UserNameSearchDto {
    pub const MAX_IDS: usize = 1000;
}
