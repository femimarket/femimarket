pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicCreateLyrics {
    pub lyrics: [u8; 2048],
}
