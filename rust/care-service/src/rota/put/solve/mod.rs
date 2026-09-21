pub mod handle;
pub mod route;

use crate::users::Availability;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct RotaPutSolve {
    pub availability: Vec<Availability>,
}
