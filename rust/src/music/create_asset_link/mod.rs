pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MusicCreateAssetLink {
    pub a_id: u64,
    pub b_id: u64,
}
