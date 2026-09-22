pub mod compute_journey;

use geo_service::postcodes::Coord;
use crate::user::Transport;

#[derive(serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Travel {
    pub from: Coord,
    pub to: Coord,
    pub transport: Transport,
    pub travel_mins: i32,
    pub departure_time: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(utoipa::OpenApi)]
#[openapi(info(title = "travel-service"), paths(compute_journey::route::compute_journey))]
pub struct ApiDoc;
