pub mod care {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use crate::care::list_shift::CareListShift;
    use crate::commands::serve::AppState;
    use crate::db_service::DbService;
    use crate::user::list_org_link::UserListOrgLink;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareSolveRotaDto {
        pub id: u64,                  // Offset 0..8   (8 bytes)
        pub availability: u64,        // Offset 8..16  (8 bytes)
        _pad: [u8; 48],               // Offset 16..64 (48 bytes)
    }

    impl CareSolveRotaDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_solve_rota(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<CareSolveRotaDto>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_solve_rota_dto: CareSolveRotaDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareSolveRotaDto) };
            let user = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may solve a rota").await?;
            let mut wanted: UserListOrgLink = unsafe { std::mem::zeroed() };
            wanted.b_id = user.id;
            wanted.b_kind = UserListOrgLink::B_KIND_USER;
            let mut found: [std::mem::MaybeUninit<UserListOrgLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = crate::user::list_org_link::handle::list_org_link(
                state.database.as_ref(),
                &wanted,
                (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_ID) | (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_KIND),
                &mut found,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            let org_id = found[..count].first().map(|org_link| unsafe { org_link.assume_init_read() }.org_id).ok_or_else(|| {
                span.record("status", 403).record("message", "only management may solve a rota");
                (StatusCode::FORBIDDEN, "only management may solve a rota")
            })?;
            let rota_shifts = Self::handle_solve_rota(
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                &state.motis_url,
                org_id,
                care_solve_rota_dto.id,
                care_solve_rota_dto.availability,
                state.weight_solver_max_seconds,
                state.weight_solver_workers,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", tracing::field::display(&error));
                (StatusCode::INTERNAL_SERVER_ERROR, "the rota could not be solved")
            })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * std::mem::size_of::<CareListShift>()) };
            Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
        }

        pub async fn handle_solve_rota(
            shift_db_service: &impl DbService,
            whitelist_db_service: &impl DbService,
            holiday_db_service: &impl DbService,
            rota_shift_db_service: &impl DbService,
            org_link_db_service: &impl DbService,
            address_db_service: &impl DbService,
            personal_db_service: &impl DbService,
            meta_db_service: &impl DbService,
            weight_db_service: &impl DbService,
            geo_db_service: &impl DbService,
            motis_url: &str,
            org_id: u64,
            rota_id: u64,
            availability: u64,
            weight_solver_max_seconds: i32,
            weight_solver_workers: i32,
        ) -> Result<Vec<CareListShift>,Box<dyn std::error::Error + Send + Sync>> {
            let (shifts, whitelists, holidays, rota_shifts, addresses, personals, metas, travels, coords, weights) = crate::commands::rota::solve::args::args(
                shift_db_service,
                whitelist_db_service,
                holiday_db_service,
                rota_shift_db_service,
                org_link_db_service,
                address_db_service,
                personal_db_service,
                meta_db_service,
                weight_db_service,
                geo_db_service,
                motis_url,
                org_id,
                rota_id,
                availability,
            )
            .await?;
            crate::commands::rota::solve::command::rota(
                rota_id,
                shifts,
                whitelists,
                holidays,
                rota_shifts,
                addresses,
                personals,
                metas,
                travels,
                coords,
                weights,
                weight_solver_max_seconds,
                weight_solver_workers,
            )
            .await
        }
    }

    mod command {
        use crate::conf::dto::care::CareSolveRotaDto;

        impl CareSolveRotaDto {

        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListNearbyShiftDto {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub min: u32,                 // Offset 8..12  (4 bytes)
        pub max: u32,                 // Offset 12..16 (4 bytes)
        pub postcode: [u8; 10],       // Offset 16..26 (10 bytes)
        _pad: [u8; 38],               // Offset 26..64 (38 bytes)
    }

    impl CareListNearbyShiftDto {
        #[tracing::instrument(skip_all)]
        pub async fn endpoint_list_nearby_shift(
            State(state): State<AppState>,
            body: Bytes,
        ) -> Result<String, (StatusCode, String)> {
            let expected_stride = std::mem::size_of::<CareListNearbyShiftDto>();
            if body.len() != expected_stride {
                return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
            }
            let care_list_nearby_shift_dto: CareListNearbyShiftDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListNearbyShiftDto) };
            let postcode = String::from_utf8_lossy(&care_list_nearby_shift_dto.postcode).trim_end_matches('\0').to_string();
            let travel_url = std::env::var("TRAVEL_URL")
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            Self::handle_list_nearby_shift(
                state.database.as_ref(),
                &travel_url,
                &postcode,
                care_list_nearby_shift_dto.min as i32,
                care_list_nearby_shift_dto.max as i32,
            )
            .await
        }

        pub async fn handle_list_nearby_shift(
            db_service: &impl crate::db_service::DbService,
            travel_url: &str,
            postcode: &str,
            min: i32,
            max: i32,
        ) -> Result<String, (StatusCode, String)> {
            Ok("".to_string())
        }
    }
}

pub mod chat {

}

pub mod geo {
}

pub mod music {
   
}

pub mod travel {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use chrono::NaiveTime;
    use chrono::TimeDelta;
    use chrono::Utc;
    use motis_service::apis::configuration::Configuration;
    use motis_service::apis::routing_api;
    use motis_service::models::Mode;
    use std::sync::Arc;
    use tokio::task::JoinSet;

    use crate::commands::serve::AppState;

    const FIRST_DEPARTURE_MINUTES: u32 = 5 * 60;
    const LAST_DEPARTURE_MINUTES: u32 = 23 * 60;
    const STEP_MINUTES: u32 = 15;
    const WALK_SPEED_METERS_PER_SECOND: f64 = 1.0;
    const BIKE_SPEED_METERS_PER_SECOND: f64 = 12.0 / 3.6;
    const MAX_TRIP_SECONDS: i64 = 90 * 60;
    const ACCESS_MAX_SECONDS: i32 = 30 * 60;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct TravelComputeJourneyDto {
        presence_mask: u64,
        pub from_lat: f64,
        pub from_long: f64,
        pub to_lat: f64,
        pub to_long: f64,
        departure_time: i64,
        pub date: i32,
        pub travel_mins: i32,
        pub transport: u8,
        _pad: [u8; 7],
    }

    impl TravelComputeJourneyDto {
        pub const TRANSPORT_PUBLIC: u8 = 0;
        pub const TRANSPORT_CAR1: u8 = 1;
        pub const TRANSPORT_SCOOTER0: u8 = 2;
        pub const TRANSPORT_BIKE0: u8 = 3;

        pub const MASK_DEPARTURE_TIME: u64 = 1 << 0;

        #[inline(always)]
        pub fn departure_time(&self) -> Option<i64> {
            if (self.presence_mask & Self::MASK_DEPARTURE_TIME) != 0 {
                Some(self.departure_time)
            } else {
                None
            }
        }

        #[inline(always)]
        pub fn set_departure_time(&mut self, departure_time: Option<i64>) {
            match departure_time {
                Some(value) => {
                    self.departure_time = value;
                    self.presence_mask |= Self::MASK_DEPARTURE_TIME;
                }
                None => {
                    self.departure_time = 0;
                    self.presence_mask &= !Self::MASK_DEPARTURE_TIME;
                }
            }
        }

        #[tracing::instrument(skip_all)]
        pub async fn endpoint_compute_journey(
            State(state): State<AppState>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, String)> {
            let expected_stride = std::mem::size_of::<TravelComputeJourneyDto>();
            if body.len() != expected_stride {
                return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
            }
            let travel_compute_journey_dto: TravelComputeJourneyDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const TravelComputeJourneyDto) };
            let travels = Self::handle_compute_journey(&state.motis_url, travel_compute_journey_dto)
                .await
                .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
            let bytes = unsafe { std::slice::from_raw_parts(travels.as_ptr() as *const u8, travels.len() * std::mem::size_of::<TravelComputeJourneyDto>()) };
            Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
        }

        pub async fn handle_compute_journey(motis_url: &str, travel_compute_journey_dto: TravelComputeJourneyDto) -> Result<Vec<TravelComputeJourneyDto>, String> {
            use chrono::TimeZone;
            let date = match travel_compute_journey_dto.date {
                0 => Utc::now().date_naive(),
                days => chrono::DateTime::from_timestamp(i64::from(days) * 86_400, 0)
                    .ok_or_else(|| format!("date {days} is out of range"))?
                    .date_naive(),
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
                (TravelComputeJourneyDto::TRANSPORT_PUBLIC, Mode::Walk, Some(WALK_SPEED_METERS_PER_SECOND), None),
                (TravelComputeJourneyDto::TRANSPORT_CAR1, Mode::Car, None, None),
                (TravelComputeJourneyDto::TRANSPORT_SCOOTER0, Mode::Car, None, None),
                (TravelComputeJourneyDto::TRANSPORT_BIKE0, Mode::Bike, None, Some(BIKE_SPEED_METERS_PER_SECOND)),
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
                    .await
                    .map_err(|e| e.to_string())?;
                    Ok::<Option<TravelComputeJourneyDto>, String>(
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
                    let departure = Utc.from_utc_datetime(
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
                        .await
                        .map_err(|e| e.to_string())?;
                        Ok::<Option<TravelComputeJourneyDto>, String>(
                            response
                                .itineraries
                                .iter()
                                .min_by_key(|i| i.end_time)
                                .map(|i| (i.start_time.with_timezone(&Utc), (i.end_time - i.start_time).num_seconds()))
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
                .collect::<Result<Vec<Option<TravelComputeJourneyDto>>, String>>()
                .map(|travels| travels.into_iter().flatten().collect())
        }
    }
}

pub mod user {
}

pub mod commands {
    pub mod rota {
        pub mod solve {
            pub mod command {
                use crate::geo::list_geo::GeoListGeo;
                use crate::travel::Travel;
                use crate::user::list_address::UserListAddress;
                use crate::user::list_meta::UserListMeta;
                use crate::user::list_personal::UserListPersonal;

                use crate::care::list_holiday::CareListHoliday;
                use crate::care::list_shift::CareListShift;
                use crate::care::list_slot::CareListSlot;
                use crate::care::list_weight::CareListWeight;
                use crate::care::list_whitelist::CareListWhitelist;

                pub async fn rota(
                    rota_id: u64,
                    shifts: Vec<CareListSlot>,
                    whitelists: Vec<CareListWhitelist>,
                    holidays: Vec<CareListHoliday>,
                    rota_shifts: Vec<CareListShift>,
                    addresses: Vec<UserListAddress>,
                    personals: Vec<UserListPersonal>,
                    metas: Vec<UserListMeta>,
                    travels: Vec<Travel>,
                    coords: Vec<GeoListGeo>,
                    weights: Vec<CareListWeight>,
                    weight_solver_max_seconds: i32,
                    weight_solver_workers: i32,
                ) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
                    let staffs = whitelists
                        .iter()
                        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                        .map(|whitelist| whitelist.staff_id)
                        .collect::<std::collections::BTreeSet<u64>>()
                        .into_iter()
                        .collect::<Vec<_>>();
                    let service_users = shifts.iter().map(|shift| shift.user_id).collect::<std::collections::BTreeSet<u64>>().into_iter().collect::<Vec<_>>();
                    let solved = super::solver::solver(
                        rota_id,
                        &shifts,
                        &staffs,
                        &service_users,
                        &whitelists,
                        &holidays,
                        &rota_shifts,
                        &addresses,
                        &personals,
                        &metas,
                        &travels,
                        &coords,
                        &weights,
                        weight_solver_max_seconds,
                        weight_solver_workers,
                    )
                    .await?;
                    solved.iter().for_each(|rota_shift| {
                        tracing::info!(
                            shift = rota_shift.slot_id,
                            staff = rota_shift.staff_id,
                            start_time = rota_shift.start_time,
                            end_time = rota_shift.end_time,
                            status = rota_shift.status
                        )
                    });
                    Ok(solved)
                }
            }

            pub mod args {
                use crate::db_service::DbService;

                use crate::care::list_holiday::CareListHoliday;
                use crate::care::list_holiday::KIND_CARE_LIST_HOLIDAY;
                use crate::care::list_shift::CareListShift;
                use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
                use crate::care::list_slot::CareListSlot;
                use crate::care::list_slot::KIND_CARE_LIST_SLOT;
                use crate::care::list_weight::CareListWeight;
                use crate::care::list_weight::KIND_CARE_LIST_WEIGHT;
                use crate::care::list_whitelist::CareListWhitelist;
                use crate::care::list_whitelist::KIND_CARE_LIST_WHITELIST;
                use crate::geo::list_geo::GeoListGeo;
                use crate::geo::list_geo::KIND_GEO_LIST_GEO;
                use crate::travel::compute_journey::TravelComputeJourney;
                use crate::travel::Travel;
                use crate::user::list_address::UserListAddress;
                use crate::user::list_address::KIND_USER_LIST_ADDRESS;
                use crate::user::list_meta::UserListMeta;
                use crate::user::list_meta::KIND_USER_LIST_META;
                use crate::user::list_org_link::UserListOrgLink;
                use crate::user::list_org_link::KIND_USER_LIST_ORG_LINK;
                use crate::user::list_personal::UserListPersonal;
                use crate::user::list_personal::KIND_USER_LIST_PERSONAL;

                pub async fn args(
                    shift_db_service: &impl DbService,
                    whitelist_db_service: &impl DbService,
                    holiday_db_service: &impl DbService,
                    rota_shift_db_service: &impl DbService,
                    org_link_db_service: &impl DbService,
                    address_db_service: &impl DbService,
                    personal_db_service: &impl DbService,
                    meta_db_service: &impl DbService,
                    weight_db_service: &impl DbService,
                    geo_db_service: &impl DbService,
                    motis_url: &str,
                    org_id: u64,
                    rota_id: u64,
                    availability: u64,
                ) -> Result<
                    (
                        Vec<CareListSlot>,
                        Vec<CareListWhitelist>,
                        Vec<CareListHoliday>,
                        Vec<CareListShift>,
                        Vec<UserListAddress>,
                        Vec<UserListPersonal>,
                        Vec<UserListMeta>,
                        Vec<Travel>,
                        Vec<GeoListGeo>,
                        Vec<CareListWeight>,
                    ),
                    Box<dyn std::error::Error + Send + Sync>,
                > {
                    let same_postcode = |country: [u8; 2], postcode: [u8; 8], geo: &GeoListGeo| {
                        geo.country == country && geo.postcode.iter().filter(|byte| **byte != 0).eq(postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
                    };
                    let mut found_org_links = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
                    let org_link_count = org_link_db_service
                        .filter1000(KIND_USER_LIST_ORG_LINK, |org_link: &UserListOrgLink| org_link.org_id == org_id, &mut found_org_links)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let org_links = found_org_links[..org_link_count].iter().map(|org_link| unsafe { org_link.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListSlot>; 1000]>::new_uninit().assume_init() };
                    let shift_count = shift_db_service
                        .filter1000(
                            KIND_CARE_LIST_SLOT,
                            |shift: &CareListSlot| {
                                org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_SHIFT && org_link.b_id == shift.id)
                                    && shift.availability != CareListSlot::AVAILABILITY_NOT_AVAILABLE
                                    && availability & (1 << shift.availability) != 0
                            },
                            &mut found_shifts,
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_whitelists = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
                    let whitelist_count = whitelist_db_service
                        .filter1000(
                            KIND_CARE_LIST_WHITELIST,
                            |whitelist: &CareListWhitelist| {
                                org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_WHITELIST && org_link.b_id == whitelist.id)
                                    && (whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id)
                                        || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                            },
                            &mut found_whitelists,
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let whitelists = found_whitelists[..whitelist_count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_holidays = unsafe { Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init() };
                    let holiday_count = holiday_db_service.limit1000(KIND_CARE_LIST_HOLIDAY, &mut found_holidays).await.map_err(|error| format!("{error:?}"))?;
                    let holidays: Vec<CareListHoliday> = found_holidays[..holiday_count]
                        .iter()
                        .map(|holiday| unsafe { holiday.assume_init_read() })
                        .filter(|holiday| {
                            whitelists.iter().any(|whitelist| whitelist.staff_id == holiday.staff_id)
                                && availability & (1 << holiday.availability) != 0
                        })
                        .collect();
                    let mut found_rota_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
                    let rota_shift_count = rota_shift_db_service
                        .filter1000(
                            KIND_CARE_LIST_SHIFT,
                            |rota_shift: &CareListShift| rota_shift.rota_id == rota_id && shifts.iter().any(|shift| shift.id == rota_shift.slot_id),
                            &mut found_rota_shifts,
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let rota_shifts = found_rota_shifts[..rota_shift_count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect::<Vec<_>>();
                    let users = whitelists
                        .iter()
                        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                        .map(|whitelist| whitelist.staff_id)
                        .chain(shifts.iter().map(|shift| shift.user_id))
                        .collect::<std::collections::BTreeSet<u64>>();
                    let mut found_addresses = unsafe { Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init() };
                    let address_count = address_db_service
                        .filter1000(KIND_USER_LIST_ADDRESS, |address: &UserListAddress| users.contains(&address.user_id), &mut found_addresses)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let addresses = found_addresses[..address_count].iter().map(|address| unsafe { address.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_personals = unsafe { Box::<[std::mem::MaybeUninit<UserListPersonal>; 1000]>::new_uninit().assume_init() };
                    let personal_count = personal_db_service
                        .filter1000(KIND_USER_LIST_PERSONAL, |personal: &UserListPersonal| users.contains(&personal.user_id), &mut found_personals)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let personals = found_personals[..personal_count].iter().map(|personal| unsafe { personal.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_metas = unsafe { Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init() };
                    let meta_count = meta_db_service
                        .filter1000(KIND_USER_LIST_META, |meta: &UserListMeta| users.contains(&meta.user_id), &mut found_metas)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let metas = found_metas[..meta_count].iter().map(|meta| unsafe { meta.assume_init_read() }).collect::<Vec<_>>();
                    let place = |user_id: u64| {
                        addresses
                            .iter()
                            .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                            .map(|address| (address.country, address.postcode))
                    };
                    let postcodes: std::collections::BTreeSet<(([u8; 2], [u8; 8]), ([u8; 2], [u8; 8]))> = whitelists
                        .iter()
                        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                        .filter_map(|whitelist| {
                            let from = place(whitelist.staff_id)?;
                            let to = place(shifts.iter().find(|shift| shift.id == whitelist.b_id)?.user_id)?;
                            (from != to).then_some((from, to))
                        })
                        .chain(
                            whitelists
                                .iter()
                                .filter(|whitelist_a| whitelist_a.b_kind == CareListWhitelist::B_KIND_SHIFT)
                                .flat_map(|whitelist_a| {
                                    whitelists
                                        .iter()
                                        .filter(move |whitelist_b| whitelist_b.b_kind == CareListWhitelist::B_KIND_SHIFT && whitelist_b.staff_id == whitelist_a.staff_id)
                                        .map(move |whitelist_b| (whitelist_a, whitelist_b))
                                })
                                .filter_map(|(whitelist_a, whitelist_b)| {
                                    let shift_a = shifts.iter().find(|shift| shift.id == whitelist_a.b_id)?;
                                    let shift_b = shifts.iter().find(|shift| shift.id == whitelist_b.b_id)?;
                                    let from = place(shift_a.user_id)?;
                                    let to = place(shift_b.user_id)?;
                                    (from != to
                                        && shift_a.earliest_start != u16::MAX
                                        && shift_a.duration_mins != u16::MAX
                                        && shift_b.latest_start != u16::MAX
                                        && i64::from(shift_a.earliest_start) + i64::from(shift_a.duration_mins) <= i64::from(shift_b.latest_start))
                                    .then_some((from, to))
                                }),
                        )
                        .collect();
                    let mut found_weights = unsafe { Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init() };
                    let weight_count = weight_db_service.limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights).await.map_err(|error| format!("{error:?}"))?;
                    let weights = found_weights[..weight_count].iter().map(|weight| unsafe { weight.assume_init_read() }).collect::<Vec<_>>();
                    let mut found_geos = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
                    let geo_count = geo_db_service
                        .filter1000(
                            KIND_GEO_LIST_GEO,
                            |geo: &GeoListGeo| addresses.iter().any(|address| same_postcode(address.country, address.postcode, geo)),
                            &mut found_geos,
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let coords = found_geos[..geo_count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect::<Vec<_>>();
                    if let Some(address) = addresses
                        .iter()
                        .find(|address| address.postcode[0] != 0 && !coords.iter().any(|geo| same_postcode(address.country, address.postcode, geo)))
                    {
                        return Err(format!("no postcode {} in {}", String::from_utf8_lossy(&address.postcode).trim_end_matches('\0'), String::from_utf8_lossy(&address.country)).into());
                    }
                    let travels = {
                        let coords = &coords;
                        futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
                            let from = coords
                                .iter()
                                .find(|geo| same_postcode(from.0, from.1, geo))
                                .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(&from.1)))?;
                            let to = coords
                                .iter()
                                .find(|geo| same_postcode(to.0, to.1, geo))
                                .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(&to.1)))?;
                            let mut travel_compute_journey: TravelComputeJourney = unsafe { std::mem::zeroed() };
                            travel_compute_journey.from_lat = from.lat;
                            travel_compute_journey.from_long = from.long;
                            travel_compute_journey.to_lat = to.lat;
                            travel_compute_journey.to_long = to.long;
                            crate::travel::compute_journey::handle::compute_journey(motis_url, travel_compute_journey)
                                .await
                                .map_err(Box::<dyn std::error::Error + Send + Sync>::from)
                        }))
                        .await?
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                    };
                    tracing::info!(
                        org_links = org_links.len(),
                        shifts = shifts.len(),
                        whitelists = whitelists.len(),
                        holidays = holidays.len(),
                        rota_shifts = rota_shifts.len(),
                        users = users.len(),
                        addresses = addresses.len(),
                        personals = personals.len(),
                        metas = metas.len(),
                        weights = weights.len(),
                        postcodes = postcodes.len(),
                        coords = coords.len(),
                        travels = travels.len()
                    );
                    Ok((shifts, whitelists, holidays, rota_shifts, addresses, personals, metas, travels, coords, weights))
                }
            }

            mod solver {
                use crate::care::list_holiday::CareListHoliday;
                use crate::care::list_shift::CareListShift;
                use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
                use crate::care::list_slot::CareListSlot;
                use crate::care::list_weight::CareListWeight;
                use crate::care::list_whitelist::CareListWhitelist;
                use crate::geo::list_geo::GeoListGeo;
                use crate::travel::Travel;
                use crate::user::list_address::UserListAddress;
                use crate::user::list_meta::UserListMeta;
                use crate::user::list_personal::UserListPersonal;

                pub async fn solver(
                    rota_id: u64,
                    shifts: &[CareListSlot],
                    staffs: &[u64],
                    service_users: &[u64],
                    whitelists: &[CareListWhitelist],
                    holidays: &[CareListHoliday],
                    rota_shifts: &[CareListShift],
                    addresses: &[UserListAddress],
                    personals: &[UserListPersonal],
                    metas: &[UserListMeta],
                    travels: &[Travel],
                    coords: &[GeoListGeo],
                    weights: &[CareListWeight],
                    weight_solver_max_seconds: i32,
                    weight_solver_workers: i32,
                ) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
                    let weight = weights.first().ok_or("weights has no row")?;
                    let time = |value: u16| (value != u16::MAX).then(|| i64::from(value));
                    let rule = |value: u8| (value != u8::MAX).then(|| i64::from(value));
                    let staff_position = |id: u64| staffs.iter().position(|staff| *staff == id).map(|position| position as i64 + 1);
                    let shift_position = |id: u64| shifts.iter().position(|shift| shift.id == id).map(|position| position as i64 + 1);
                    let point = |lat: f64, long: f64| {
                        coords
                            .iter()
                            .position(|geo| geo.lat == lat && geo.long == long)
                            .map(|position| position as i64 + 1)
                    };
                    let home = |user_id: u64| {
                        addresses
                            .iter()
                            .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                            .and_then(|address| {
                                coords.iter().find(|geo| {
                                    geo.country == address.country && geo.postcode.iter().filter(|byte| **byte != 0).eq(address.postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
                                })
                            })
                            .and_then(|geo| point(geo.lat, geo.long))
                            .map(Some)
                            .ok_or_else(|| format!("user {user_id} has no postcode in coords"))
                    };
                    let pinned = |shift: &CareListSlot, nth: usize| {
                        rota_shifts
                            .iter()
                            .filter(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.status == CareListShift::STATUS_TRUE)
                            .nth(nth)
                            .map(|rota_shift| staff_position(rota_shift.staff_id).ok_or_else(|| format!("shift {} pins staff {} who is not whitelisted", shift.id, rota_shift.staff_id)))
                            .transpose()
                    };
                    let whitelisted = whitelists
                        .iter()
                        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                        .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, shift_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1)))
                        .chain(
                            whitelists
                                .iter()
                                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                                .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, staff_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1))),
                        )
                        .collect::<Vec<_>>();
                    let away = holidays
                        .iter()
                        .filter_map(|holiday| Some((staff_position(holiday.staff_id)?, i64::from(holiday.availability) + 1, i64::from(holiday.is_on != 0))))
                        .collect::<Vec<_>>();
                    let routes = travels
                        .iter()
                        .map(|travel| {
                            Ok((
                                point(travel.from_lat, travel.from_long).ok_or("a travel starts at no postcode in coords")?,
                                point(travel.to_lat, travel.to_long).ok_or("a travel ends at no postcode in coords")?,
                            ))
                        })
                        .collect::<Result<Vec<_>, &str>>()?;
                    let lists = std::collections::BTreeMap::from([
                        (
                            "shifts_service_user_id",
                            shifts
                                .iter()
                                .map(|shift| {
                                    service_users
                                        .iter()
                                        .position(|service_user| *service_user == shift.user_id)
                                        .map(|position| Some(position as i64 + 1))
                                        .ok_or_else(|| format!("shift {} has no service user", shift.id))
                                })
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("shifts_availability", shifts.iter().map(|shift| Some(i64::from(shift.availability) + 1)).collect()),
                        (
                            "shifts_earliest_start",
                            shifts
                                .iter()
                                .map(|shift| time(shift.earliest_start).map(Some).ok_or_else(|| format!("shift {} has no earliest_start", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        (
                            "shifts_latest_start",
                            shifts
                                .iter()
                                .map(|shift| time(shift.latest_start).map(Some).ok_or_else(|| format!("shift {} has no latest_start", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("shifts_ideal_start", shifts.iter().map(|shift| time(shift.ideal_start)).collect()),
                        ("shifts_permissioned_from", shifts.iter().map(|shift| time(shift.permissioned_from)).collect()),
                        ("shifts_permissioned_to", shifts.iter().map(|shift| time(shift.permissioned_to)).collect()),
                        (
                            "shifts_duration_mins",
                            shifts
                                .iter()
                                .map(|shift| time(shift.duration_mins).map(Some).ok_or_else(|| format!("shift {} has no duration_mins", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        (
                            "shifts_max_late_mins",
                            shifts
                                .iter()
                                .map(|shift| rule(shift.max_late_mins).map(Some).ok_or_else(|| format!("shift {} has no max_late_mins", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("shifts_start_time", shifts.iter().map(|shift| time(shift.start_time)).collect()),
                        (
                            "shifts_weight",
                            shifts
                                .iter()
                                .map(|shift| rule(shift.weight).map(Some).ok_or_else(|| format!("shift {} has no weight", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        (
                            "shifts_max_early_leave_min",
                            shifts
                                .iter()
                                .map(|shift| rule(shift.max_early_leave_min).map(Some).ok_or_else(|| format!("shift {} has no max_early_leave_min", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        (
                            "shifts_staffs_early_leave_count",
                            shifts
                                .iter()
                                .map(|shift| rule(shift.staffs_early_leave_count).map(Some).ok_or_else(|| format!("shift {} has no staffs_early_leave_count", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("shifts_gender", shifts.iter().map(|shift| rule(shift.gender).map(|gender| gender + 1)).collect()),
                        ("shifts_staff1_id", shifts.iter().map(|shift| pinned(shift, 0)).collect::<Result<Vec<_>, String>>()?),
                        ("shifts_staff2_id", shifts.iter().map(|shift| pinned(shift, 1)).collect::<Result<Vec<_>, String>>()?),
                        (
                            "shifts_staffs_required",
                            shifts
                                .iter()
                                .map(|shift| rule(shift.staffs_required).map(Some).ok_or_else(|| format!("shift {} has no staffs_required", shift.id)))
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("staffs_postcode", staffs.iter().map(|staff| home(*staff)).collect::<Result<Vec<_>, String>>()?),
                        (
                            "staffs_gender",
                            staffs
                                .iter()
                                .map(|staff| personals.iter().find(|personal| personal.user_id == *staff).and_then(|personal| rule(personal.gender)).map(|gender| gender + 1))
                                .collect(),
                        ),
                        (
                            "staffs_transport",
                            staffs
                                .iter()
                                .map(|staff| {
                                    metas
                                        .iter()
                                        .find(|meta| meta.user_id == *staff)
                                        .and_then(|meta| rule(meta.transport))
                                        .map(|transport| Some(transport + 1))
                                        .ok_or_else(|| format!("staff {staff} has no transport"))
                                })
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("staffs_break_mins", staffs.iter().map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_mins))).collect()),
                        (
                            "staffs_break_required_after_mins",
                            staffs
                                .iter()
                                .map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_required_after_mins)))
                                .collect(),
                        ),
                        (
                            "staffs_availability",
                            staffs
                                .iter()
                                .map(|staff| {
                                    metas
                                        .iter()
                                        .find(|meta| meta.user_id == *staff)
                                        .map(|meta| Some(meta.availability as i64))
                                        .ok_or_else(|| format!("staff {staff} has no availability"))
                                })
                                .collect::<Result<Vec<_>, String>>()?,
                        ),
                        ("service_users_postcode", service_users.iter().map(|service_user| home(*service_user)).collect::<Result<Vec<_>, String>>()?),
                        (
                            "service_users_distinct_staff_per_day",
                            service_users
                                .iter()
                                .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.distinct_staff_per_day)))
                                .collect(),
                        ),
                        (
                            "service_users_staff_call_per_day",
                            service_users
                                .iter()
                                .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.staff_call_per_day)))
                                .collect(),
                        ),
                        ("whitelists_staff_id", whitelisted.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                        ("whitelists_b_id", whitelisted.iter().map(|(_, b, _)| Some(*b)).collect()),
                        ("whitelists_b_kind", whitelisted.iter().map(|(_, _, b_kind)| Some(*b_kind)).collect()),
                        ("holidays_staff_id", away.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                        ("holidays_availability", away.iter().map(|(_, availability, _)| Some(*availability)).collect()),
                        ("holidays_is_on", away.iter().map(|(_, _, is_on)| Some(*is_on)).collect()),
                        ("travels_from", routes.iter().map(|(from, _)| Some(*from)).collect()),
                        ("travels_to", routes.iter().map(|(_, to)| Some(*to)).collect()),
                        ("travels_transport", travels.iter().map(|travel| Some(i64::from(travel.transport) + 1)).collect()),
                        ("travels_travel_mins", travels.iter().map(|travel| Some(i64::from(travel.travel_mins))).collect()),
                        ("travels_departure_time", travels.iter().map(|travel| travel.departure_time().map(|time| time.rem_euclid(24 * 60 * 60) / 60)).collect()),
                    ]);
                    let scalars = std::collections::BTreeMap::from([
                        ("weight_min_same_client_gap_mins", weight.weight_min_same_client_gap_mins),
                        ("weight_penalty_partial_double_up", weight.weight_penalty_partial_double_up),
                        ("weight_penalty_per_minute_early_leave", weight.weight_penalty_per_minute_early_leave),
                        ("weight_penalty_per_minute_late", weight.weight_penalty_per_minute_late),
                        ("weight_penalty_per_minute_permissioned_stretch", weight.weight_penalty_per_minute_permissioned_stretch),
                        ("weight_penalty_per_minute_start_moved", weight.weight_penalty_per_minute_start_moved),
                        ("weight_penalty_per_minute_travel", weight.weight_penalty_per_minute_travel),
                        ("weight_penalty_per_taxi_journey", weight.weight_penalty_per_taxi_journey),
                        ("weight_penalty_uncovered_visit", weight.weight_penalty_uncovered_visit),
                    ]);
                    let model = std::env::temp_dir().join("solve.mzn");
                    std::fs::write(&model, include_str!("solve.mzn"))?;
                    let data = std::env::temp_dir().join("solve.dzn");
                    std::fs::write(
                        &data,
                        lists
                            .iter()
                            .map(|(name, values)| format!("{name} = [{}];\n", values.iter().map(|value| value.as_ref().map_or("<>".to_string(), i64::to_string)).collect::<Vec<_>>().join(", ")))
                            .chain(scalars.iter().map(|(name, value)| format!("{name} = {value};\n")))
                            .collect::<String>(),
                    )?;
                    let solved = tokio::process::Command::new("minizinc")
                        .args(["--solver", "cp-sat"])
                        .arg("--time-limit")
                        .arg((i64::from(weight_solver_max_seconds) * 1000).to_string())
                        .arg("--parallel")
                        .arg(weight_solver_workers.to_string())
                        .arg(&model)
                        .arg(&data)
                        .output()
                        .await?;
                    if !solved.status.success() {
                        return Err(format!(
                            "minizinc exited {}: {}",
                            solved.status,
                            String::from_utf8_lossy(&solved.stderr)
                        )
                        .into());
                    }
                    let stdout = String::from_utf8(solved.stdout)?;
                    let numbers = stdout
                        .rsplit("----------")
                        .nth(1)
                        .ok_or_else(|| format!("minizinc found no rota: {stdout}"))?
                        .split_whitespace()
                        .map(str::parse::<i64>)
                        .collect::<Result<Vec<_>, _>>()?;
                    let penalty = numbers.first().ok_or_else(|| format!("minizinc found no rota: {stdout}"))?;
                    tracing::info!(penalty);
                    let placements = numbers[1..]
                        .chunks_exact(3)
                        .map(|placement| Ok((usize::try_from(placement[0])?, usize::try_from(placement[1])?, u32::try_from(placement[2])?)))
                        .collect::<Result<Vec<(usize, usize, u32)>, std::num::TryFromIntError>>()?;
                    placements
                        .iter()
                        .map(|(placed, staff, minute)| {
                            let shift = shifts.get(placed - 1).ok_or_else(|| format!("minizinc placed shift {placed} which is not in the list"))?;
                            let staff = staffs.get(staff - 1).ok_or_else(|| format!("minizinc placed staff {staff} who is not in the list"))?;
                            let duration_mins = time(shift.duration_mins).ok_or_else(|| format!("shift {} has no duration_mins", shift.id))?;
                            Ok(match rota_shifts
                                .iter()
                                .find(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.staff_id == *staff && rota_shift.status == CareListShift::STATUS_TRUE)
                            {
                                Some(pinned_rota_shift) => *pinned_rota_shift,
                                None => {
                                    let mut rota_shift: CareListShift = unsafe { std::mem::zeroed() };
                                    rota_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                                    rota_shift.rota_id = rota_id;
                                    rota_shift.staff_id = *staff;
                                    rota_shift.slot_id = shift.id;
                                    rota_shift.start_time = minute * 60;
                                    rota_shift.end_time = (minute + u32::try_from(duration_mins)?) * 60 % (24 * 60 * 60);
                                    rota_shift.status = CareListShift::STATUS_FALSE;
                                    rota_shift
                                }
                            })
                        })
                        .collect()
                }
            }
        }
    }
}
