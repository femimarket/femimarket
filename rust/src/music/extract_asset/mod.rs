pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct MusicExtractAssetDto {
    pub asset_id: u64,
    pub extract_type: u8,
    _pad: [u8; 55],
}
impl MusicExtractAssetDto {
    pub const EXTRACT_TYPE_IMAGE: u8 = 0;
    pub const EXTRACT_TYPE_GENRE: u8 = 1;
    pub const EXTRACT_TYPE_LYRICS: u8 = 2;
    pub const HEADER_SYLT: u8 = 0x01;
    pub const HEADER_USLT: u8 = 0x02;
    pub const SEPARATOR_LINE: u8 = 0x1D;
    pub const SEPARATOR_WORD: u8 = 0x1E;
    pub const SEPARATOR_PART: u8 = 0x1F;
    pub const LAST_END_MS: u32 = 5_000;
}
