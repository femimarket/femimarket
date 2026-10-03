pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct ChatListPostFilterDto {
    _pad: [u8; 64],
}
impl ChatListPostFilterDto {
    pub const MAX_IDS: usize = 1000;
}
