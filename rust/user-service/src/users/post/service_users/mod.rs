pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct UserPostServiceUser {
    pub first_name: String,
    pub last_name: String,
}
