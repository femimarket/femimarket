pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicListAsset {
    pub id: u64,
    pub kind: u8,
    pub user_id: u64,
    pub name: [u8; 64],
    pub asset_type: u8,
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
