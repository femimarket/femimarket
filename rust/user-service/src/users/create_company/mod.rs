pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct UserCreateCompany {
    pub first_name: String,
    pub reason: String,
}
