pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct MusicListAssetLink {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub a_id: u64,
    pub b_id: u64,
    _pad: [u8; 32],
}

pub const KIND_MUSIC_LIST_ASSET_LINK: u8 = 12;
