pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct MusicListAsset {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub asset_type: u8,
    pub name: [u8; 39],
}

impl MusicListAsset {
    pub const ASSET_TYPE_SONG: u8 = 0;
    pub const ASSET_TYPE_INSTRUMENTAL: u8 = 1;
    pub const ASSET_TYPE_FRONT_COVER: u8 = 2;
    pub const ASSET_TYPE_PROTAGONIST: u8 = 3;
    pub const ASSET_TYPE_SCENE: u8 = 4;
    pub const ASSET_TYPE_VIDEO: u8 = 5;
}

pub const KIND_MUSIC_LIST_ASSET: u8 = 8;
