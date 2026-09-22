pub mod handle;
pub mod route;

use user_service::users::Availability;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct RotaSolve {
    pub availability: Vec<Availability>,
}
