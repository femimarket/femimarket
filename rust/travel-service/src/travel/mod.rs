pub mod post;
pub mod route;

use geo_service::postcodes::Coord;
use user_service::users::Transport;

#[derive(serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Travel {
    pub from: Coord,
    pub to: Coord,
    pub transport: Transport,
    pub travel_mins: i32,
    pub departure_time: Option<chrono::DateTime<chrono::Utc>>,
}
