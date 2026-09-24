pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ChatCreatePost {
    pub body: [u8; 1120],
}
