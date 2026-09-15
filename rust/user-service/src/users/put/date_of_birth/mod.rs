pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct UserPutDateOfBirth {
    pub date_of_birth: chrono::NaiveDate,
    pub reason: String,
}
