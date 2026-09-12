pub mod get;
pub mod route;

use crate::country::Country;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Coord {
    pub lat: f64,
    pub long: f64,
}

#[derive(Clone, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Postcode {
    pub country: Country,
    pub id: String,
    pub geom: Coord,
}
