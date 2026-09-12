pub mod handle;
pub mod route;

use crate::shifts::Status;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct ShiftPutStatus {
    pub status: Status,
    pub reason: String,
}
