pub mod handle;
pub mod route;

use chrono::NaiveDate;

use geo_service::postcodes::Coord;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct TravelPostTravel {
    pub from: Coord,
    pub to: Coord,
    pub date: Option<NaiveDate>,
}
