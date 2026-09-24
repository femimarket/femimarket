pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicListLyrics {
    pub id: u64,
    pub kind: u8,
    pub lyrics: [u8; 2048],
}

pub const KIND_MUSIC_LIST_LYRICS: u8 = 9;
