use chrono::{NaiveTime, TimeDelta, TimeZone, Utc};
use motis_service::apis::configuration::Configuration;
use motis_service::apis::routing_api;
use motis_service::models::Mode;
use std::sync::Arc;
use tokio::task::JoinSet;
use crate::user::Transport;
use geo_service::postcodes::Coord;

use super::TravelComputeJourney;
use crate::travel::Travel;

const FIRST_DEPARTURE_MINUTES: u32 = 5 * 60;
const LAST_DEPARTURE_MINUTES: u32 = 23 * 60;
const STEP_MINUTES: u32 = 15;
const WALK_SPEED_METERS_PER_SECOND: f64 = 1.0;
const BIKE_SPEED_METERS_PER_SECOND: f64 = 12.0 / 3.6;
const MAX_TRIP_SECONDS: i64 = 90 * 60;
const ACCESS_MAX_SECONDS: i32 = 30 * 60;

pub async fn compute_journey(motis_url: &str, travel_compute_journey: TravelComputeJourney) -> Result<Vec<Travel>, String> {
    let date = travel_compute_journey.date.unwrap_or_else(|| Utc::now().date_naive());
    let from = Coord { lat: travel_compute_journey.from_lat, long: travel_compute_journey.from_long };
    let to = Coord { lat: travel_compute_journey.to_lat, long: travel_compute_journey.to_long };
    let configuration = Arc::new({
        let mut c = Configuration::new();
        c.base_path = motis_url.trim_end_matches('/').to_string();
        c
    });

    let direct = [
        (Transport::Public, Mode::Walk, Some(WALK_SPEED_METERS_PER_SECOND), None),
        (Transport::Car1, Mode::Car, None, None),
        (Transport::Scooter0, Mode::Car, None, None),
        (Transport::Bike0, Mode::Bike, None, Some(BIKE_SPEED_METERS_PER_SECOND)),
    ]
    .into_iter()
    .map(|(transport, mode, pedestrian_speed, cycling_speed)| {
        let configuration = configuration.clone();
        async move {
            let from_place = format!("{},{}", from.lat, from.long);
            let to_place = format!("{},{}", to.lat, to.long);
            let response = routing_api::plan(
                &configuration,
                &from_place,
                &to_place,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                pedestrian_speed,
                cycling_speed,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(false),
                None,
                None,
                Some(vec![mode]),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(MAX_TRIP_SECONDS as i32),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
            Ok::<Option<Travel>, String>(
                response
                    .direct
                    .iter()
                    .map(|i| i.duration as i64)
                    .min()
                    .filter(|secs| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                    .map(|secs| Travel {
                        from,
                        to,
                        transport,
                        travel_mins: ((secs + 30) / 60) as i32,
                        departure_time: None,
                    }),
            )
        }
    })
    .collect::<JoinSet<_>>()
    .join_all()
    .await;

    let transit = (FIRST_DEPARTURE_MINUTES..=LAST_DEPARTURE_MINUTES)
        .step_by(STEP_MINUTES as usize)
        .map(|minutes| {
            let departure = Utc.from_utc_datetime(
                &(date.and_time(NaiveTime::MIN) + TimeDelta::minutes(minutes as i64)),
            );
            let configuration = configuration.clone();
            async move {
                let from_place = format!("{},{}", from.lat, from.long);
                let to_place = format!("{},{}", to.lat, to.long);
                let response = routing_api::plan(
                    &configuration,
                    &from_place,
                    &to_place,
                    None,
                    None,
                    None,
                    Some(departure.fixed_offset()),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(WALK_SPEED_METERS_PER_SECOND),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(false),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(ACCESS_MAX_SECONDS),
                    Some(ACCESS_MAX_SECONDS),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;
                Ok::<Option<Travel>, String>(
                    response
                        .itineraries
                        .iter()
                        .min_by_key(|i| i.end_time)
                        .map(|i| (i.start_time.with_timezone(&Utc), (i.end_time - i.start_time).num_seconds()))
                        .filter(|(_, secs)| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                        .map(|(start_time, secs)| Travel {
                            from,
                            to,
                            transport: Transport::Public,
                            travel_mins: ((secs + 30) / 60) as i32,
                            departure_time: Some(start_time),
                        }),
                )
            }
        })
        .collect::<JoinSet<_>>()
        .join_all()
        .await;

    direct
        .into_iter()
        .chain(transit)
        .collect::<Result<Vec<Option<Travel>>, String>>()
        .map(|travels| travels.into_iter().flatten().collect())
}
