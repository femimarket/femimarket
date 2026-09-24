pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ChatCreateReply {
    pub post_id: u64,
    pub body: [u8; 1120],
}
