use chrono::NaiveTime;
use chrono::TimeDelta;
use chrono::Utc;
use motis_service::apis::configuration::Configuration;
use motis_service::apis::routing_api;
use motis_service::models::Mode;
use std::sync::Arc;
use tokio::task::JoinSet;
use crate::travel::compute_journey::TravelComputeJourneyDto;
const FIRST_DEPARTURE_MINUTES: u32 = 5 * 60;
const LAST_DEPARTURE_MINUTES: u32 = 23 * 60;
const STEP_MINUTES: u32 = 15;
const WALK_SPEED_METERS_PER_SECOND: f64 = 1.0;
const BIKE_SPEED_METERS_PER_SECOND: f64 = 12.0 / 3.6;
const MAX_TRIP_SECONDS: i64 = 90 * 60;
const ACCESS_MAX_SECONDS: i32 = 30 * 60;
pub(crate) async fn compute_journey(
    motis_url: &str,
    travel_compute_journey_dto: TravelComputeJourneyDto,
) -> Result<Vec<TravelComputeJourneyDto>, &'static str> {
    use chrono::TimeZone;
    let date = match travel_compute_journey_dto.date {
        0 => Utc::now().date_naive(),
        days => {
            chrono::DateTime::from_timestamp(i64::from(days) * 86_400, 0)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!("date {days} is out of range"),
                            ),
                        );
                    "a date is out of range"
                })?
                .date_naive()
        }
    };
    let mut travel: TravelComputeJourneyDto = unsafe { std::mem::zeroed() };
    travel.from_lat = travel_compute_journey_dto.from_lat;
    travel.from_long = travel_compute_journey_dto.from_long;
    travel.to_lat = travel_compute_journey_dto.to_lat;
    travel.to_long = travel_compute_journey_dto.to_long;
    let configuration = Arc::new({
        let mut c = Configuration::new();
        c.base_path = motis_url.trim_end_matches('/').to_string();
        c
    });
    let direct = [
        (
            TravelComputeJourneyDto::TRANSPORT_PUBLIC,
            Mode::Walk,
            Some(WALK_SPEED_METERS_PER_SECOND),
            None,
        ),
        (TravelComputeJourneyDto::TRANSPORT_CAR1, Mode::Car, None, None),
        (TravelComputeJourneyDto::TRANSPORT_SCOOTER0, Mode::Car, None, None),
        (
            TravelComputeJourneyDto::TRANSPORT_BIKE0,
            Mode::Bike,
            None,
            Some(BIKE_SPEED_METERS_PER_SECOND),
        ),
    ]
        .into_iter()
        .map(|(transport, mode, pedestrian_speed, cycling_speed)| {
            let configuration = configuration.clone();
            async move {
                let from_place = format!("{},{}", travel.from_lat, travel.from_long);
                let to_place = format!("{},{}", travel.to_lat, travel.to_long);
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
                    .await?;
                Ok::<
                    Option<TravelComputeJourneyDto>,
                    motis_service::apis::Error<routing_api::PlanError>,
                >(
                    response
                        .direct
                        .iter()
                        .map(|i| i.duration as i64)
                        .min()
                        .filter(|secs| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                        .map(|secs| TravelComputeJourneyDto {
                            transport,
                            travel_mins: ((secs + 30) / 60) as i32,
                            ..travel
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
            let departure = Utc
                .from_utc_datetime(
                    &(date.and_time(NaiveTime::MIN) + TimeDelta::minutes(minutes as i64)),
                );
            let configuration = configuration.clone();
            async move {
                let from_place = format!("{},{}", travel.from_lat, travel.from_long);
                let to_place = format!("{},{}", travel.to_lat, travel.to_long);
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
                    .await?;
                Ok::<
                    Option<TravelComputeJourneyDto>,
                    motis_service::apis::Error<routing_api::PlanError>,
                >(
                    response
                        .itineraries
                        .iter()
                        .min_by_key(|i| i.end_time)
                        .map(|i| (
                            i.start_time.with_timezone(&Utc),
                            (i.end_time - i.start_time).num_seconds(),
                        ))
                        .filter(|(_, secs)| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                        .map(|(start_time, secs)| {
                            let mut transit = TravelComputeJourneyDto {
                                transport: TravelComputeJourneyDto::TRANSPORT_PUBLIC,
                                travel_mins: ((secs + 30) / 60) as i32,
                                ..travel
                            };
                            transit.set_departure_time(Some(start_time.timestamp()));
                            transit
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
        .collect::<
            Result<
                Vec<Option<TravelComputeJourneyDto>>,
                motis_service::apis::Error<routing_api::PlanError>,
            >,
        >()
        .map(|travels| travels.into_iter().flatten().collect())
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "motis could not plan a journey"
        })
}
