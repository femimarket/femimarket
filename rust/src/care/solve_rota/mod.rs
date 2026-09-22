pub mod handle;
pub mod route;

use geo_service::postcodes::Postcode;
use travel_service::travel::Travel;

use crate::care::bans::Ban;
use crate::care::holidays::Holiday;
use crate::care::shifts::Shift;
use crate::care::weights::Weight;
use crate::care::whitelists::Whitelist;
use crate::user::User;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct CareSolveRota {
    pub shifts: Vec<Shift>,
    pub users: Vec<User>,
    pub whitelists: Vec<Whitelist>,
    pub bans: Vec<Ban>,
    pub holidays: Vec<Holiday>,
    pub travels: Vec<Travel>,
    pub coords: Vec<Postcode>,
    pub weights: Vec<Weight>,
}
