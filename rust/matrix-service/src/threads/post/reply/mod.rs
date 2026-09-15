pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ThreadPostReply {
    pub post_id: String,
    pub user_id: String,
    pub body: String,
}
