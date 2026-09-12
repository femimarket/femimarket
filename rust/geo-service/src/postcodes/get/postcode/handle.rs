use tokio_postgres::Client;

use crate::country::Country;
use crate::postcodes::{Coord, Postcode};

pub async fn postcode(client: &Client, country: Country, postcode: &str) -> Result<Option<Postcode>, tokio_postgres::Error> {
    client
        .query_opt(include_str!("postcode.sql"), &[&country.to_string(), &postcode])
        .await
        .map(|row| row.map(|row| Postcode { country, id: row.get("id"), geom: Coord { lat: row.get("lat"), long: row.get("long") } }))
}
