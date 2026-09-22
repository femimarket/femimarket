pub mod handle;
pub mod route;

use chrono::NaiveDate;

#[derive(serde::Deserialize, utoipa::IntoParams)]
pub struct TravelComputeJourney {
    pub from_lat: f64,
    pub from_long: f64,
    pub to_lat: f64,
    pub to_long: f64,
    pub date: Option<NaiveDate>,
}
