pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct UserCreateServiceUser {
    pub first_name: String,
    pub last_name: String,
}
