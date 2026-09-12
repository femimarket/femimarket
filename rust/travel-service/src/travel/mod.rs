pub mod post;
pub mod route;

use geo_service::postcodes::Coord;
use mysql_async::prelude::FromValue;

#[derive(Clone, Copy, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum Transport {
    Public,
    Car1,
    Scooter0,
    Bike0,
}

#[derive(serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Travel {
    pub from: Coord,
    pub to: Coord,
    pub transport: Transport,
    pub travel_mins: i32,
    pub departure_time: Option<chrono::DateTime<chrono::Utc>>,
}
