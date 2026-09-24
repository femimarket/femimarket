pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LyricsCreate {
    pub lyrics: [u8; 2048],
}
