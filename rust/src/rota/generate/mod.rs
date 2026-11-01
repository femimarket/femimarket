pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct RotaGenerateDto {
    pub post_id: u64,
    pub records_text_id: u64,
    pub strictness: u8,
    pub favor: u8,
    pub lawless: u8,
    pub compute: u8,
    _pad: [u8; 44],
}
