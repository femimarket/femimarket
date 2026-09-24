pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicListAssetLink {
    pub id: u64,
    pub kind: u8,
    pub a_id: u64,
    pub b_id: u64,
}

pub const KIND_MUSIC_LIST_ASSET_LINK: u8 = 12;
