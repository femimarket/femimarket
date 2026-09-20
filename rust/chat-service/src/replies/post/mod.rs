pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ReplyPost {
    pub post_id: i64,
    pub body: String,
}
