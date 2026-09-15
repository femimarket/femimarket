pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ReplyPostReply {
    pub post_id: String,
    pub body: String,
}
