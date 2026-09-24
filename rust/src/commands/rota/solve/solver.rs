use crate::care::list_holiday::CareListHoliday;
use crate::care::list_shift::CareListShift;
use crate::care::list_weight::CareListWeight;
use crate::care::list_whitelist::CareListWhitelist;
use crate::geo::list_geo::GeoListGeo;
use crate::travel::Travel;
use crate::user::list_user::UserListUser;

pub async fn solver(
    shifts: &[CareListShift],
    staffs: &[UserListUser],
    service_users: &[UserListUser],
    whitelists: &[CareListWhitelist],
    holidays: &[CareListHoliday],
    travels: &[Travel],
    coords: &[GeoListGeo],
    weights: &[CareListWeight],
) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let weight = weights.first().ok_or("weights has no row")?;
    let minutes = |time: u32| i64::from(time / 60);
    let staff_position = |id: u64| staffs.iter().position(|staff| staff.id == id).map(|position| position as i64 + 1);
    let shift_position = |id: u64| shifts.iter().position(|shift| shift.id == id).map(|position| position as i64 + 1);
    let point = |lat: f64, long: f64| {
        coords
            .iter()
            .position(|geo| geo.lat == lat && geo.long == long)
            .map(|position| position as i64 + 1)
    };
    let home = |user: &UserListUser| {
        user.postcode()
            .and_then(|postcode| coords.iter().find(|geo| geo.id.iter().filter(|byte| **byte != 0).eq(postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))))
            .and_then(|geo| point(geo.lat, geo.long))
            .map(Some)
            .ok_or_else(|| format!("user {} has no postcode in coords", user.id))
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
                        .position(|service_user| service_user.id == shift.service_user_id)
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
                .map(|shift| shift.earliest_start().map(minutes).map(Some).ok_or_else(|| format!("shift {} has no earliest_start", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_latest_start",
            shifts
                .iter()
                .map(|shift| shift.latest_start().map(minutes).map(Some).ok_or_else(|| format!("shift {} has no latest_start", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("shifts_ideal_start", shifts.iter().map(|shift| shift.ideal_start().map(minutes)).collect()),
        ("shifts_permissioned_from", shifts.iter().map(|shift| shift.permissioned_from().map(minutes)).collect()),
        ("shifts_permissioned_to", shifts.iter().map(|shift| shift.permissioned_to().map(minutes)).collect()),
        (
            "shifts_duration_mins",
            shifts
                .iter()
                .map(|shift| shift.duration_mins().map(i64::from).map(Some).ok_or_else(|| format!("shift {} has no duration_mins", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_max_late_mins",
            shifts
                .iter()
                .map(|shift| shift.max_late_mins().map(i64::from).map(Some).ok_or_else(|| format!("shift {} has no max_late_mins", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_start_time",
            shifts
                .iter()
                .map(|shift| shift.start_time().filter(|_| shift.status == CareListShift::STATUS_TRUE).map(minutes))
                .collect(),
        ),
        ("shifts_weight", shifts.iter().map(|shift| Some(i64::from(shift.weight))).collect()),
        ("shifts_max_early_leave_min", shifts.iter().map(|shift| Some(i64::from(shift.max_early_leave_min))).collect()),
        ("shifts_staffs_early_leave_count", shifts.iter().map(|shift| Some(i64::from(shift.staffs_early_leave_count))).collect()),
        ("shifts_gender", shifts.iter().map(|shift| shift.gender().map(|gender| i64::from(gender) + 1)).collect()),
        (
            "shifts_staff1_id",
            shifts
                .iter()
                .map(|shift| {
                    shift
                        .staff1_id()
                        .filter(|_| shift.status == CareListShift::STATUS_TRUE)
                        .map(|staff1_id| staff_position(staff1_id).ok_or_else(|| format!("shift {} pins staff {staff1_id} who is not whitelisted", shift.id)))
                        .transpose()
                })
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_staff2_id",
            shifts
                .iter()
                .map(|shift| {
                    shift
                        .staff2_id()
                        .filter(|_| shift.status == CareListShift::STATUS_TRUE)
                        .map(|staff2_id| staff_position(staff2_id).ok_or_else(|| format!("shift {} pins staff {staff2_id} who is not whitelisted", shift.id)))
                        .transpose()
                })
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("shifts_staffs_required", shifts.iter().map(|shift| Some(i64::from(shift.staffs_required))).collect()),
        ("shifts_status", shifts.iter().map(|shift| Some(i64::from(shift.status == CareListShift::STATUS_TRUE))).collect()),
        ("staffs_postcode", staffs.iter().map(|staff| home(staff)).collect::<Result<Vec<_>, String>>()?),
        ("staffs_gender", staffs.iter().map(|staff| staff.gender().map(|gender| i64::from(gender) + 1)).collect()),
        (
            "staffs_transport",
            staffs
                .iter()
                .map(|staff| staff.transport().map(|transport| Some(i64::from(transport) + 1)).ok_or_else(|| format!("staff {} has no transport", staff.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("staffs_break_mins", staffs.iter().map(|staff| staff.break_mins().map(i64::from)).collect()),
        ("staffs_break_required_after_mins", staffs.iter().map(|staff| staff.break_required_after_mins().map(i64::from)).collect()),
        ("staffs_monday_morning", staffs.iter().map(|staff| Some(i64::from(staff.monday_morning != 0))).collect()),
        ("staffs_monday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.monday_lunch != 0))).collect()),
        ("staffs_monday_tea", staffs.iter().map(|staff| Some(i64::from(staff.monday_tea != 0))).collect()),
        ("staffs_monday_evening", staffs.iter().map(|staff| Some(i64::from(staff.monday_evening != 0))).collect()),
        ("staffs_monday_night", staffs.iter().map(|staff| Some(i64::from(staff.monday_night != 0))).collect()),
        ("staffs_tuesday_morning", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_morning != 0))).collect()),
        ("staffs_tuesday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_lunch != 0))).collect()),
        ("staffs_tuesday_tea", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_tea != 0))).collect()),
        ("staffs_tuesday_evening", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_evening != 0))).collect()),
        ("staffs_tuesday_night", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_night != 0))).collect()),
        ("staffs_wednesday_morning", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_morning != 0))).collect()),
        ("staffs_wednesday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_lunch != 0))).collect()),
        ("staffs_wednesday_tea", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_tea != 0))).collect()),
        ("staffs_wednesday_evening", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_evening != 0))).collect()),
        ("staffs_wednesday_night", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_night != 0))).collect()),
        ("staffs_thursday_morning", staffs.iter().map(|staff| Some(i64::from(staff.thursday_morning != 0))).collect()),
        ("staffs_thursday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.thursday_lunch != 0))).collect()),
        ("staffs_thursday_tea", staffs.iter().map(|staff| Some(i64::from(staff.thursday_tea != 0))).collect()),
        ("staffs_thursday_evening", staffs.iter().map(|staff| Some(i64::from(staff.thursday_evening != 0))).collect()),
        ("staffs_thursday_night", staffs.iter().map(|staff| Some(i64::from(staff.thursday_night != 0))).collect()),
        ("staffs_friday_morning", staffs.iter().map(|staff| Some(i64::from(staff.friday_morning != 0))).collect()),
        ("staffs_friday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.friday_lunch != 0))).collect()),
        ("staffs_friday_tea", staffs.iter().map(|staff| Some(i64::from(staff.friday_tea != 0))).collect()),
        ("staffs_friday_evening", staffs.iter().map(|staff| Some(i64::from(staff.friday_evening != 0))).collect()),
        ("staffs_friday_night", staffs.iter().map(|staff| Some(i64::from(staff.friday_night != 0))).collect()),
        ("staffs_saturday_morning", staffs.iter().map(|staff| Some(i64::from(staff.saturday_morning != 0))).collect()),
        ("staffs_saturday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.saturday_lunch != 0))).collect()),
        ("staffs_saturday_tea", staffs.iter().map(|staff| Some(i64::from(staff.saturday_tea != 0))).collect()),
        ("staffs_saturday_evening", staffs.iter().map(|staff| Some(i64::from(staff.saturday_evening != 0))).collect()),
        ("staffs_saturday_night", staffs.iter().map(|staff| Some(i64::from(staff.saturday_night != 0))).collect()),
        ("staffs_sunday_morning", staffs.iter().map(|staff| Some(i64::from(staff.sunday_morning != 0))).collect()),
        ("staffs_sunday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.sunday_lunch != 0))).collect()),
        ("staffs_sunday_tea", staffs.iter().map(|staff| Some(i64::from(staff.sunday_tea != 0))).collect()),
        ("staffs_sunday_evening", staffs.iter().map(|staff| Some(i64::from(staff.sunday_evening != 0))).collect()),
        ("staffs_sunday_night", staffs.iter().map(|staff| Some(i64::from(staff.sunday_night != 0))).collect()),
        ("service_users_postcode", service_users.iter().map(|service_user| home(service_user)).collect::<Result<Vec<_>, String>>()?),
        ("service_users_distinct_staff_per_day", service_users.iter().map(|service_user| service_user.distinct_staff_per_day().map(i64::from)).collect()),
        ("service_users_staff_call_per_day", service_users.iter().map(|service_user| service_user.staff_call_per_day().map(i64::from)).collect()),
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
        .arg((i64::from(weight.weight_solver_max_seconds) * 1000).to_string())
        .arg("--parallel")
        .arg(weight.weight_solver_workers.to_string())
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
    shifts
        .iter()
        .copied()
        .enumerate()
        .map(|(index, mut shift)| {
            let crew = placements
                .iter()
                .filter(|(placed, _, _)| *placed == index + 1)
                .filter_map(|(_, staff, _)| staffs.get(staff - 1))
                .map(|staff| staff.id)
                .collect::<Vec<_>>();
            match placements.iter().find(|(placed, _, _)| *placed == index + 1) {
                None => Ok(shift),
                Some((_, _, minute)) => {
                    let pinned1 = shift.staff1_id().filter(|_| shift.status == CareListShift::STATUS_TRUE);
                    let pinned2 = shift.staff2_id().filter(|_| shift.status == CareListShift::STATUS_TRUE);
                    let staff1_id = pinned1.or_else(|| crew.iter().copied().find(|id| Some(*id) != pinned2));
                    let staff2_id = pinned2.or_else(|| crew.iter().copied().find(|id| Some(*id) != staff1_id));
                    let start_time = minute * 60;
                    let duration_mins = shift
                        .duration_mins()
                        .ok_or_else(|| format!("shift {} has no duration_mins", shift.id))?;
                    shift.set_staff1_id(staff1_id);
                    shift.set_staff2_id(staff2_id);
                    shift.set_start_time(Some(start_time));
                    shift.set_end_time(Some((start_time + u32::try_from(duration_mins)? * 60) % (24 * 60 * 60)));
                    Ok(shift)
                }
            }
        })
        .collect()
}
