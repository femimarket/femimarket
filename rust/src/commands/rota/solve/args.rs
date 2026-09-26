use crate::db_service::DbService;

use crate::care::list_holiday::CareListHoliday;
use crate::care::list_holiday::KIND_CARE_LIST_HOLIDAY;
use crate::care::list_shift::CareListShift;
use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
use crate::care::list_weight::CareListWeight;
use crate::care::list_weight::KIND_CARE_LIST_WEIGHT;
use crate::care::list_whitelist::CareListWhitelist;
use crate::care::list_whitelist::KIND_CARE_LIST_WHITELIST;
use crate::geo::list_geo::GeoListGeo;
use crate::geo::list_geo::KIND_GEO_LIST_GEO;
use crate::travel::compute_journey::TravelComputeJourney;
use crate::travel::Travel;
use crate::user::list_user::UserListUser;
use crate::user::list_user::KIND_USER_LIST_USER;

pub async fn args(
    shift_db_service: &impl DbService,
    whitelist_db_service: &impl DbService,
    holiday_db_service: &impl DbService,
    user_db_service: &impl DbService,
    weight_db_service: &impl DbService,
    geo_db_service: &impl DbService,
    motis_url: &str,
    company_id: u64,
    availability: Vec<u8>,
) -> Result<
    (
        Vec<CareListShift>,
        Vec<UserListUser>,
        Vec<CareListWhitelist>,
        Vec<CareListHoliday>,
        Vec<Travel>,
        Vec<GeoListGeo>,
        Vec<CareListWeight>,
    ),
    Box<dyn std::error::Error + Send + Sync>,
> {
    let same_postcode = |postcode: [u8; 8], geo: &GeoListGeo| geo.postcode.iter().filter(|byte| **byte != 0).eq(postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()));
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.company_id == company_id, &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shifts = found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .flat_map(|shift| {
            availability.iter().filter(move |slot| shift.availability & (1 << *slot) != 0).map(move |slot| {
                let mut visit = shift;
                visit.availability = 1 << *slot;
                visit
            })
        })
        .collect::<Vec<_>>();
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id() == Some(company_id), &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let users: Vec<UserListUser> = found_users[..user_count]
        .iter()
        .map(|user| unsafe { user.assume_init_read() })
        .map(|mut user| {
            user.set_password(None);
            user
        })
        .collect();
    let mut found_whitelists = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
    let whitelist_count = whitelist_db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |whitelist: &CareListWhitelist| {
                whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id)
                    || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF
                        && users.iter().any(|user| user.id == whitelist.staff_id)
                        && users.iter().any(|user| user.id == whitelist.b_id)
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
                && availability.contains(&holiday.availability)
        })
        .collect();
    let postcodes: std::collections::BTreeSet<([u8; 8], [u8; 8])> = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .filter_map(|whitelist| {
            let from = users.iter().find(|user| user.id == whitelist.staff_id)?.postcode()?;
            let to = shifts
                .iter()
                .find(|shift| shift.id == whitelist.b_id)
                .and_then(|shift| users.iter().find(|user| user.id == shift.service_user_id))?
                .postcode()?;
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
                    let from = users.iter().find(|user| user.id == shift_a.service_user_id)?.postcode()?;
                    let to = users.iter().find(|user| user.id == shift_b.service_user_id)?.postcode()?;
                    (from != to
                        && i64::from(shift_a.earliest_start()?) + i64::from(shift_a.duration_mins()?) * 60
                            <= i64::from(shift_b.latest_start()?))
                    .then_some((from, to))
                }),
        )
        .collect();
    let mut found_weights = unsafe { Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init() };
    let weight_count = weight_db_service.limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights).await.map_err(|error| format!("{error:?}"))?;
    let weights = found_weights[..weight_count].iter().map(|weight| unsafe { weight.assume_init_read() }).collect::<Vec<_>>();
    let country = user_db_service
        .id::<UserListUser>(company_id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .and_then(|user| user.country())
        .ok_or_else(|| format!("user {company_id} has no country"))?;
    let staffs = users
        .iter()
        .filter(|user| whitelists.iter().any(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && user.id == whitelist.staff_id))
        .collect::<Vec<_>>();
    let service_users = users
        .iter()
        .filter(|user| shifts.iter().any(|shift| user.id == shift.service_user_id))
        .collect::<Vec<_>>();
    let mut found_geos = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
    let geo_count = geo_db_service
        .filter1000(
            KIND_GEO_LIST_GEO,
            |geo: &GeoListGeo| {
                geo.country == country
                    && staffs
                        .iter()
                        .chain(service_users.iter())
                        .any(|user| user.postcode().is_some_and(|postcode| same_postcode(postcode, geo)))
            },
            &mut found_geos,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    let coords = found_geos[..geo_count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect::<Vec<_>>();
    if let Some(postcode) = staffs
        .iter()
        .chain(service_users.iter())
        .filter_map(|user| user.postcode())
        .find(|postcode| !coords.iter().any(|geo| same_postcode(*postcode, geo)))
    {
        return Err(format!("no postcode {} in {}", String::from_utf8_lossy(&postcode).trim_end_matches('\0'), String::from_utf8_lossy(&country)).into());
    }
    let travels = {
        let coords = &coords;
        futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
            let from = coords
                .iter()
                .find(|geo| same_postcode(*from, geo))
                .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(from)))?;
            let to = coords
                .iter()
                .find(|geo| same_postcode(*to, geo))
                .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(to)))?;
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
        shifts = shifts.len(),
        users = users.len(),
        staffs = staffs.len(),
        service_users = service_users.len(),
        whitelists = whitelists.len(),
        holidays = holidays.len(),
        weights = weights.len(),
        postcodes = postcodes.len(),
        coords = coords.len(),
        travels = travels.len()
    );
    Ok((shifts, users, whitelists, holidays, travels, coords, weights))
}
