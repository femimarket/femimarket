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
}
