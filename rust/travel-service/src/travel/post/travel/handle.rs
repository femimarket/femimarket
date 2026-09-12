use super::TravelPostTravel;
use crate::commands::travel::command;
use crate::travel::Travel;

pub async fn travel(motis_url: &str, body: TravelPostTravel) -> Result<Vec<Travel>, String> {
    command::travel(motis_url, body).await
}
