pub mod create;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicLyrics {
    pub id: u64,
    pub lyrics: [u8; 2048],
}
