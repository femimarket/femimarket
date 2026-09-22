pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ShiftUpdateStatus {
    pub status: bool,
    pub reason: String,
}
