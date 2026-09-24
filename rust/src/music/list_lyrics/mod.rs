pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicListLyrics {
    pub id: u64,
    pub lyrics: [u8; 2048],
}
