use mysql_async::prelude::*;
use mysql_async::{Pool, params};
use travel_service::travel::post::travel::TravelPostTravel;

use crate::bans::Ban;
use crate::holidays::Holiday;
use crate::prefers::Prefer;
use crate::shifts::Shift;
use crate::users::{Availability, User};
use crate::weights::Weight;
use crate::whitelists::Whitelist;

pub async fn rota(
    database_url: &str,
    geo_database_url: &str,
    motis_url: &str,
    parent_id: &str,
    availability: Vec<Availability>,
) -> Result<(), Box<dyn std::error::Error>> {
    let pool = Pool::new(database_url);
    let mut conn = pool.get_conn().await?;
    let availabilities = serde_json::to_string(&availability)?;
    let shifts: Vec<Shift> = conn
        .exec(
            include_str!("shifts.sql"),
            params! { "parent_id" => parent_id, "availabilities" => &availabilities },
        )
        .await?;
    let shift_ids =
        serde_json::to_string(&shifts.iter().map(|shift| &shift.id).collect::<Vec<_>>())?;
    let whitelists: Vec<Whitelist> = conn
        .exec(include_str!("whitelists.sql"), params! { "shift_ids" => &shift_ids })
        .await?;
    let prefers: Vec<Prefer> = conn
        .exec(include_str!("prefers.sql"), params! { "shift_ids" => &shift_ids })
        .await?;
    let staff_ids = serde_json::to_string(
        &whitelists.iter().map(|whitelist| &whitelist.staff_id).collect::<Vec<_>>(),
    )?;
    let holidays: Vec<Holiday> = conn
        .exec(
            include_str!("holidays.sql"),
            params! { "staff_ids" => &staff_ids, "availabilities" => &availabilities },
        )
        .await?;
    let bans: Vec<Ban> = conn
        .exec(include_str!("bans.sql"), params! { "staff_ids" => &staff_ids })
        .await?;
    let users: Vec<User> = conn
        .exec(include_str!("users.sql"), params! { "parent_id" => parent_id })
        .await?;
    let postcodes: Vec<(String, String)> = conn
        .exec(include_str!("postcodes.sql"), params! { "shift_ids" => &shift_ids })
        .await?;
    let weights: Vec<Weight> = conn.exec(include_str!("weights.sql"), ()).await?;
    let country = conn
        .exec_first::<Option<String>, _, _>(
            include_str!("country.sql"),
            params! { "parent_id" => parent_id },
        )
        .await?
        .flatten()
        .ok_or_else(|| format!("user {parent_id} has no country"))?;
    let country: geo_service::country::Country =
        serde_json::from_value(serde_json::Value::String(country))?;
    drop(conn);
    pool.disconnect().await?;
    let staffs = users
        .iter()
        .filter(|user| whitelists.iter().any(|whitelist| whitelist.staff_id == user.id))
        .collect::<Vec<_>>();
    let service_users = users
        .iter()
        .filter(|user| shifts.iter().any(|shift| shift.service_user_id == user.id))
        .collect::<Vec<_>>();
    let (client, connection) =
        tokio_postgres::connect(geo_database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    let client = &client;
    let coords = futures::future::try_join_all(
        staffs
            .iter()
            .chain(service_users.iter())
            .filter_map(|user| user.postcode.as_deref())
            .map(|postcode| async move {
                geo_service::postcodes::get::postcode::handle::postcode(client, country, postcode)
                    .await?
                    .ok_or_else(|| {
                        Box::<dyn std::error::Error>::from(format!(
                            "no postcode {postcode} in {country}"
                        ))
                    })
            }),
    )
    .await?;
    let coords = &coords;
    let travels = futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
        let from = coords
            .iter()
            .find(|postcode| postcode.id == *from)
            .ok_or_else(|| format!("no coords for postcode {from}"))?;
        let to = coords
            .iter()
            .find(|postcode| postcode.id == *to)
            .ok_or_else(|| format!("no coords for postcode {to}"))?;
        travel_service::travel::post::travel::handle::travel(
            motis_url,
            TravelPostTravel { from: from.geom, to: to.geom, date: None },
        )
        .await
        .map_err(Box::<dyn std::error::Error>::from)
    }))
    .await?
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    tracing::info!(
        shifts = shifts.len(),
        users = users.len(),
        staffs = staffs.len(),
        service_users = service_users.len(),
        whitelists = whitelists.len(),
        prefers = prefers.len(),
        holidays = holidays.len(),
        bans = bans.len(),
        weights = weights.len(),
        postcodes = postcodes.len(),
        coords = coords.len(),
        travels = travels.len()
    );
    Ok(())
}
