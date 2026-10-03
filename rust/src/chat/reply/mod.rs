pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct ChatReplyDto {
    /// the post the message is written in
    pub post_id: u64,
    /// the schema the message follows, a `GraphListLink` link type: `LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY`
    pub link_type: u8,
    _pad: [u8; 55],
}
