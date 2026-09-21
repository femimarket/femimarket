pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct RotaPost {
    pub note: String,
}
