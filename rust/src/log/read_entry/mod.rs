pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct LogReadEntryDto {
    pub log_id: u64,
    pub skip: u64,
    pub count: u64,
    _pad: [u8; 40],
}
impl LogReadEntryDto {
    pub const MAX_COUNT: u64 = 16;
}
