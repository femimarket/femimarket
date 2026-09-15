pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ThreadPostThread {
    pub id: String,
    pub user_id: String,
    pub body: String,
}
