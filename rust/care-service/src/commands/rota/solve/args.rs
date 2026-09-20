use chrono::Timelike;
use db_service::DbService;
use geo_service::postcodes::Postcode;
use travel_service::travel::post::travel::TravelPostTravel;
use travel_service::travel::Travel;

use crate::bans::Ban;
use crate::holidays::Holiday;
use crate::prefers::Prefer;
use crate::shifts::{Shift, Status};
use crate::users::{Availability, User};
use crate::weights::Weight;
use crate::whitelists::Whitelist;

pub async fn args(
    db_service: &impl DbService,
    geo_database_url: &str,
    motis_url: &str,
    parent_id: i64,
    availability: Vec<Availability>,
) -> Result<
    (
        Vec<Shift>,
        Vec<User>,
        Vec<User>,
        Vec<Whitelist>,
        Vec<Prefer>,
        Vec<Ban>,
        Vec<Holiday>,
        Vec<Travel>,
        Vec<Postcode>,
        Vec<Weight>,
    ),
    Box<dyn std::error::Error + Send + Sync>,
> {
    let shifts = db_service
        .filter1::<Shift, i64>("shifts", "parent_id", parent_id)
        .await?
        .into_iter()
        .filter(|shift| {
            (shift.status == Status::Blueprint || shift.status == Status::Proposed)
                && availability.contains(&shift.availability)
        })
        .collect::<Vec<_>>();
    let whitelists = db_service
        .limit1000::<Whitelist>("whitelists")
        .await?
        .into_iter()
        .filter(|whitelist| shifts.iter().any(|shift| shift.id == whitelist.shift_id))
        .collect::<Vec<_>>();
    let prefers = db_service
        .limit1000::<Prefer>("prefers")
        .await?
        .into_iter()
        .filter(|prefer| shifts.iter().any(|shift| shift.id == prefer.shift_id))
        .collect::<Vec<_>>();
    let holidays: Vec<Holiday> = db_service
        .limit1000::<Holiday>("holidays")
        .await?
        .into_iter()
        .filter(|holiday| {
            whitelists.iter().any(|whitelist| whitelist.staff_id == holiday.staff_id)
                && availability.contains(&holiday.availability)
        })
        .collect();
    let bans: Vec<Ban> = db_service
        .limit1000::<Ban>("bans")
        .await?
        .into_iter()
        .filter(|ban| {
            whitelists.iter().any(|whitelist| whitelist.staff_id == ban.staff1_id)
                && whitelists.iter().any(|whitelist| whitelist.staff_id == ban.staff2_id)
        })
        .collect();
    let users: Vec<User> = db_service
        .filter1::<User, i64>("users", "company_id", parent_id)
        .await?
        .into_iter()
        .map(|user| User { password: None, ..user })
        .collect();
    let postcodes: std::collections::BTreeSet<(String, String)> = whitelists
        .iter()
        .filter_map(|whitelist| {
            let from = users.iter().find(|user| user.id == whitelist.staff_id)?.postcode.clone()?;
            let to = shifts
                .iter()
                .find(|shift| shift.id == whitelist.shift_id)
                .and_then(|shift| users.iter().find(|user| user.id == shift.service_user_id))?
                .postcode
                .clone()?;
            (from != to).then_some((from, to))
        })
        .chain(
            whitelists
                .iter()
                .flat_map(|whitelist_a| {
                    whitelists
                        .iter()
                        .filter(move |whitelist_b| whitelist_b.staff_id == whitelist_a.staff_id)
                        .map(move |whitelist_b| (whitelist_a, whitelist_b))
                })
                .filter_map(|(whitelist_a, whitelist_b)| {
                    let shift_a = shifts.iter().find(|shift| shift.id == whitelist_a.shift_id)?;
                    let shift_b = shifts.iter().find(|shift| shift.id == whitelist_b.shift_id)?;
                    let from = users.iter().find(|user| user.id == shift_a.service_user_id)?.postcode.clone()?;
                    let to = users.iter().find(|user| user.id == shift_b.service_user_id)?.postcode.clone()?;
                    (from != to
                        && i64::from(shift_a.earliest_start?.num_seconds_from_midnight()) + i64::from(shift_a.duration_mins?) * 60
                            <= i64::from(shift_b.latest_start?.num_seconds_from_midnight()))
                    .then_some((from, to))
                }),
        )
        .collect();
    let weights = db_service.limit1000::<Weight>("weights").await?;
    let country: geo_service::country::Country = serde_json::from_value(serde_json::Value::String(
        db_service
            .id::<User>("users", parent_id)
            .await?
            .and_then(|user| user.country)
            .ok_or_else(|| format!("user {parent_id} has no country"))?,
    ))?;
    let staffs = users
        .iter()
        .filter(|user| whitelists.iter().any(|whitelist| user.id == whitelist.staff_id))
        .cloned()
        .collect::<Vec<_>>();
    let service_users = users
        .iter()
        .filter(|user| shifts.iter().any(|shift| user.id == shift.service_user_id))
        .cloned()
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
                        Box::<dyn std::error::Error + Send + Sync>::from(format!(
                            "no postcode {postcode} in {country}"
                        ))
                    })
            }),
    )
    .await?;
    let travels = {
        let coords = &coords;
        futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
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
            .map_err(Box::<dyn std::error::Error + Send + Sync>::from)
        }))
        .await?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
    };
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
    Ok((shifts, staffs, service_users, whitelists, prefers, bans, holidays, travels, coords, weights))
}
