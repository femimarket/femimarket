use chrono::Timelike;
use geo_service::postcodes::Postcode;
use travel_service::travel::Travel;

use crate::bans::Ban;
use crate::holidays::Holiday;
use crate::prefers::Prefer;
use crate::shifts::{Shift, Status};
use crate::users::User;
use crate::weights::Weight;
use crate::whitelists::Whitelist;

pub async fn solver(
    shifts: &[Shift],
    staffs: &[User],
    service_users: &[User],
    whitelists: &[Whitelist],
    prefers: &[Prefer],
    bans: &[Ban],
    holidays: &[Holiday],
    travels: &[Travel],
    coords: &[Postcode],
    weights: &[Weight],
) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let weight = weights.first().ok_or("weights has no row")?;
    let minutes = |time: chrono::NaiveTime| i64::from(time.num_seconds_from_midnight() / 60);
    let staff_position = |id: i64| staffs.iter().position(|staff| staff.id == id).map(|position| position as i64 + 1);
    let shift_position = |id: i64| shifts.iter().position(|shift| shift.id == id).map(|position| position as i64 + 1);
    let point = |lat: f64, long: f64| {
        coords
            .iter()
            .position(|postcode| postcode.geom.lat == lat && postcode.geom.long == long)
            .map(|position| position as i64 + 1)
    };
    let home = |user: &User| {
        user.postcode
            .as_deref()
            .and_then(|id| coords.iter().find(|postcode| postcode.id == id))
            .and_then(|postcode| point(postcode.geom.lat, postcode.geom.long))
            .map(Some)
            .ok_or_else(|| format!("user {} has no postcode in coords", user.id))
    };
    let whitelisted = whitelists
        .iter()
        .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, shift_position(whitelist.shift_id)?)))
        .collect::<Vec<_>>();
    let preferred = prefers
        .iter()
        .filter_map(|prefer| Some((staff_position(prefer.staff_id)?, shift_position(prefer.shift_id)?)))
        .collect::<Vec<_>>();
    let banned = bans
        .iter()
        .filter_map(|ban| Some((staff_position(ban.staff1_id)?, staff_position(ban.staff2_id)?)))
        .collect::<Vec<_>>();
    let away = holidays
        .iter()
        .filter_map(|holiday| Some((staff_position(holiday.staff_id)?, holiday.availability as i64 + 1, i64::from(holiday.is_on))))
        .collect::<Vec<_>>();
    let routes = travels
        .iter()
        .map(|travel| {
            Ok((
                point(travel.from.lat, travel.from.long).ok_or("a travel starts at no postcode in coords")?,
                point(travel.to.lat, travel.to.long).ok_or("a travel ends at no postcode in coords")?,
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
        ("shifts_availability", shifts.iter().map(|shift| Some(shift.availability as i64 + 1)).collect()),
        (
            "shifts_earliest_start",
            shifts
                .iter()
                .map(|shift| shift.earliest_start.map(minutes).map(Some).ok_or_else(|| format!("shift {} has no earliest_start", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_latest_start",
            shifts
                .iter()
                .map(|shift| shift.latest_start.map(minutes).map(Some).ok_or_else(|| format!("shift {} has no latest_start", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("shifts_ideal_start", shifts.iter().map(|shift| shift.ideal_start.map(minutes)).collect()),
        ("shifts_permissioned_from", shifts.iter().map(|shift| shift.permissioned_from.map(minutes)).collect()),
        ("shifts_permissioned_to", shifts.iter().map(|shift| shift.permissioned_to.map(minutes)).collect()),
        (
            "shifts_duration_mins",
            shifts
                .iter()
                .map(|shift| shift.duration_mins.map(i64::from).map(Some).ok_or_else(|| format!("shift {} has no duration_mins", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_max_late_mins",
            shifts
                .iter()
                .map(|shift| shift.max_late_mins.map(i64::from).map(Some).ok_or_else(|| format!("shift {} has no max_late_mins", shift.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        (
            "shifts_start_time",
            shifts
                .iter()
                .map(|shift| shift.start_time.filter(|_| shift.status == Status::Proposed).map(minutes))
                .collect(),
        ),
        ("shifts_weight", shifts.iter().map(|shift| Some(i64::from(shift.weight))).collect()),
        ("shifts_max_early_leave_min", shifts.iter().map(|shift| Some(i64::from(shift.max_early_leave_min))).collect()),
        ("shifts_staffs_early_leave_count", shifts.iter().map(|shift| Some(i64::from(shift.staffs_early_leave_count))).collect()),
        ("shifts_gender", shifts.iter().map(|shift| shift.gender.map(|gender| gender as i64 + 1)).collect()),
        (
            "shifts_staff1_id",
            shifts
                .iter()
                .map(|shift| {
                    shift
                        .staff1_id
                        .filter(|_| shift.status == Status::Proposed)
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
                        .staff2_id
                        .filter(|_| shift.status == Status::Proposed)
                        .map(|staff2_id| staff_position(staff2_id).ok_or_else(|| format!("shift {} pins staff {staff2_id} who is not whitelisted", shift.id)))
                        .transpose()
                })
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("shifts_staffs_required", shifts.iter().map(|shift| Some(i64::from(shift.staffs_required))).collect()),
        ("shifts_status", shifts.iter().map(|shift| Some(shift.status as i64 + 1)).collect()),
        ("staffs_postcode", staffs.iter().map(|staff| home(staff)).collect::<Result<Vec<_>, String>>()?),
        ("staffs_gender", staffs.iter().map(|staff| staff.gender.map(|gender| gender as i64 + 1)).collect()),
        (
            "staffs_transport",
            staffs
                .iter()
                .map(|staff| staff.transport.map(|transport| Some(transport as i64 + 1)).ok_or_else(|| format!("staff {} has no transport", staff.id)))
                .collect::<Result<Vec<_>, String>>()?,
        ),
        ("staffs_break_mins", staffs.iter().map(|staff| staff.break_mins.map(i64::from)).collect()),
        ("staffs_break_required_after_mins", staffs.iter().map(|staff| staff.break_required_after_mins.map(i64::from)).collect()),
        ("staffs_monday_morning", staffs.iter().map(|staff| Some(i64::from(staff.monday_morning))).collect()),
        ("staffs_monday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.monday_lunch))).collect()),
        ("staffs_monday_tea", staffs.iter().map(|staff| Some(i64::from(staff.monday_tea))).collect()),
        ("staffs_monday_evening", staffs.iter().map(|staff| Some(i64::from(staff.monday_evening))).collect()),
        ("staffs_monday_night", staffs.iter().map(|staff| Some(i64::from(staff.monday_night))).collect()),
        ("staffs_tuesday_morning", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_morning))).collect()),
        ("staffs_tuesday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_lunch))).collect()),
        ("staffs_tuesday_tea", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_tea))).collect()),
        ("staffs_tuesday_evening", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_evening))).collect()),
        ("staffs_tuesday_night", staffs.iter().map(|staff| Some(i64::from(staff.tuesday_night))).collect()),
        ("staffs_wednesday_morning", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_morning))).collect()),
        ("staffs_wednesday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_lunch))).collect()),
        ("staffs_wednesday_tea", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_tea))).collect()),
        ("staffs_wednesday_evening", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_evening))).collect()),
        ("staffs_wednesday_night", staffs.iter().map(|staff| Some(i64::from(staff.wednesday_night))).collect()),
        ("staffs_thursday_morning", staffs.iter().map(|staff| Some(i64::from(staff.thursday_morning))).collect()),
        ("staffs_thursday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.thursday_lunch))).collect()),
        ("staffs_thursday_tea", staffs.iter().map(|staff| Some(i64::from(staff.thursday_tea))).collect()),
        ("staffs_thursday_evening", staffs.iter().map(|staff| Some(i64::from(staff.thursday_evening))).collect()),
        ("staffs_thursday_night", staffs.iter().map(|staff| Some(i64::from(staff.thursday_night))).collect()),
        ("staffs_friday_morning", staffs.iter().map(|staff| Some(i64::from(staff.friday_morning))).collect()),
        ("staffs_friday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.friday_lunch))).collect()),
        ("staffs_friday_tea", staffs.iter().map(|staff| Some(i64::from(staff.friday_tea))).collect()),
        ("staffs_friday_evening", staffs.iter().map(|staff| Some(i64::from(staff.friday_evening))).collect()),
        ("staffs_friday_night", staffs.iter().map(|staff| Some(i64::from(staff.friday_night))).collect()),
        ("staffs_saturday_morning", staffs.iter().map(|staff| Some(i64::from(staff.saturday_morning))).collect()),
        ("staffs_saturday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.saturday_lunch))).collect()),
        ("staffs_saturday_tea", staffs.iter().map(|staff| Some(i64::from(staff.saturday_tea))).collect()),
        ("staffs_saturday_evening", staffs.iter().map(|staff| Some(i64::from(staff.saturday_evening))).collect()),
        ("staffs_saturday_night", staffs.iter().map(|staff| Some(i64::from(staff.saturday_night))).collect()),
        ("staffs_sunday_morning", staffs.iter().map(|staff| Some(i64::from(staff.sunday_morning))).collect()),
        ("staffs_sunday_lunch", staffs.iter().map(|staff| Some(i64::from(staff.sunday_lunch))).collect()),
        ("staffs_sunday_tea", staffs.iter().map(|staff| Some(i64::from(staff.sunday_tea))).collect()),
        ("staffs_sunday_evening", staffs.iter().map(|staff| Some(i64::from(staff.sunday_evening))).collect()),
        ("staffs_sunday_night", staffs.iter().map(|staff| Some(i64::from(staff.sunday_night))).collect()),
        ("service_users_postcode", service_users.iter().map(|service_user| home(service_user)).collect::<Result<Vec<_>, String>>()?),
        ("service_users_distinct_staff_per_day", service_users.iter().map(|service_user| service_user.distinct_staff_per_day.map(i64::from)).collect()),
        ("service_users_staff_call_per_day", service_users.iter().map(|service_user| service_user.staff_call_per_day.map(i64::from)).collect()),
        ("whitelists_staff_id", whitelisted.iter().map(|(staff, _)| Some(*staff)).collect()),
        ("whitelists_shift_id", whitelisted.iter().map(|(_, shift)| Some(*shift)).collect()),
        ("prefers_staff_id", preferred.iter().map(|(staff, _)| Some(*staff)).collect()),
        ("prefers_shift_id", preferred.iter().map(|(_, shift)| Some(*shift)).collect()),
        ("bans_staff1_id", banned.iter().map(|(staff1, _)| Some(*staff1)).collect()),
        ("bans_staff2_id", banned.iter().map(|(_, staff2)| Some(*staff2)).collect()),
        ("holidays_staff_id", away.iter().map(|(staff, _, _)| Some(*staff)).collect()),
        ("holidays_availability", away.iter().map(|(_, availability, _)| Some(*availability)).collect()),
        ("holidays_is_on", away.iter().map(|(_, _, is_on)| Some(*is_on)).collect()),
        ("travels_from", routes.iter().map(|(from, _)| Some(*from)).collect()),
        ("travels_to", routes.iter().map(|(_, to)| Some(*to)).collect()),
        ("travels_transport", travels.iter().map(|travel| Some(travel.transport as i64 + 1)).collect()),
        ("travels_travel_mins", travels.iter().map(|travel| Some(i64::from(travel.travel_mins))).collect()),
        ("travels_departure_time", travels.iter().map(|travel| travel.departure_time.map(|time| minutes(time.time()))).collect()),
    ]);
    let scalars = std::collections::BTreeMap::from([
        ("weight_min_same_client_gap_mins", weight.weight_min_same_client_gap_mins),
        ("weight_penalty_non_preferred_worker", weight.weight_penalty_non_preferred_worker),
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
    let lists_json = std::env::temp_dir().join("solve.lists.json");
    std::fs::write(&lists_json, serde_json::to_vec(&lists)?)?;
    let scalars_json = std::env::temp_dir().join("solve.weights.json");
    std::fs::write(&scalars_json, serde_json::to_vec(&scalars)?)?;
    let solved = tokio::process::Command::new("minizinc")
        .args(["--solver", "cp-sat"])
        .arg("--time-limit")
        .arg((i64::from(weight.weight_solver_max_seconds) * 1000).to_string())
        .arg("--parallel")
        .arg(weight.weight_solver_workers.to_string())
        .arg(&model)
        .arg(&lists_json)
        .arg(&scalars_json)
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
    let (penalty, placements): (i64, Vec<(usize, usize, u32)>) = serde_json::from_str(
        stdout
            .rsplit("----------")
            .nth(1)
            .ok_or_else(|| format!("minizinc found no rota: {stdout}"))?,
    )?;
    tracing::info!(penalty);
    shifts
        .iter()
        .enumerate()
        .map(|(index, shift)| {
            let crew = placements
                .iter()
                .filter(|(placed, _, _)| *placed == index + 1)
                .filter_map(|(_, staff, _)| staffs.get(staff - 1))
                .map(|staff| staff.id)
                .collect::<Vec<_>>();
            match placements.iter().find(|(placed, _, _)| *placed == index + 1) {
                None => Ok(shift.clone()),
                Some((_, _, minute)) => {
                    let pinned1 = shift.staff1_id.filter(|_| shift.status == Status::Proposed);
                    let pinned2 = shift.staff2_id.filter(|_| shift.status == Status::Proposed);
                    let staff1_id = pinned1.or_else(|| crew.iter().copied().find(|id| Some(*id) != pinned2));
                    let staff2_id = pinned2.or_else(|| crew.iter().copied().find(|id| Some(*id) != staff1_id));
                    let start_time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(minute * 60, 0)
                        .ok_or_else(|| format!("minizinc started shift {} at minute {minute}", shift.id))?;
                    let duration_mins = shift
                        .duration_mins
                        .ok_or_else(|| format!("shift {} has no duration_mins", shift.id))?;
                    Ok(Shift {
                        staff1_id,
                        staff2_id,
                        start_time: Some(start_time),
                        end_time: Some(start_time + chrono::TimeDelta::minutes(i64::from(duration_mins))),
                        ..shift.clone()
                    })
                }
            }
        })
        .collect()
}
