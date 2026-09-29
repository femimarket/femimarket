use super::*;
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
    travels: &[TravelComputeJourneyDto],
    coords: &[GeoListGeo],
    weights: &[CareListWeight],
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListShift>, &'static str> {
    let weight = weights.first().ok_or("weights has no row")?;
    let time = |value: u16| (value != u16::MAX).then(|| i64::from(value));
    let rule = |value: u8| (value != u8::MAX).then(|| i64::from(value));
    let staff_position = |id: u64| {
        staffs.iter().position(|staff| *staff == id).map(|position| position as i64 + 1)
    };
    let shift_position = |id: u64| {
        shifts
            .iter()
            .position(|shift| shift.id == id)
            .map(|position| position as i64 + 1)
    };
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
                coords
                    .iter()
                    .find(|geo| {
                        geo.country == address.country
                            && geo
                                .postcode
                                .iter()
                                .filter(|byte| **byte != 0)
                                .eq(
                                    address
                                        .postcode
                                        .iter()
                                        .filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()),
                                )
                    })
            })
            .and_then(|geo| point(geo.lat, geo.long))
            .map(Some)
            .ok_or_else(|| {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!("user {user_id} has no postcode in coords"),
                        ),
                    );
                "a user has no postcode in coords"
            })
    };
    let pinned = |shift: &CareListSlot, nth: usize| {
        rota_shifts
            .iter()
            .filter(|rota_shift| {
                rota_shift.slot_id == shift.id
                    && rota_shift.status == CareListShift::STATUS_TRUE
            })
            .nth(nth)
            .map(|rota_shift| {
                staff_position(rota_shift.staff_id)
                    .ok_or_else(|| {
                        tracing::Span::current()
                            .record(
                                "message",
                                tracing::field::display(
                                    format_args!(
                                        "shift {} pins staff {} who is not whitelisted", shift.id,
                                        rota_shift.staff_id
                                    ),
                                ),
                            );
                        "a shift pins a staff who is not whitelisted"
                    })
            })
            .transpose()
    };
    let whitelisted = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .filter_map(|whitelist| Some((
            staff_position(whitelist.staff_id)?,
            shift_position(whitelist.b_id)?,
            i64::from(whitelist.b_kind) + 1,
        )))
        .chain(
            whitelists
                .iter()
                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                .filter_map(|whitelist| Some((
                    staff_position(whitelist.staff_id)?,
                    staff_position(whitelist.b_id)?,
                    i64::from(whitelist.b_kind) + 1,
                ))),
        )
        .collect::<Vec<_>>();
    let away = holidays
        .iter()
        .filter_map(|holiday| Some((
            staff_position(holiday.staff_id)?,
            i64::from(holiday.availability) + 1,
            i64::from(holiday.is_on != 0),
        )))
        .collect::<Vec<_>>();
    let routes = travels
        .iter()
        .map(|travel| {
            Ok((
                point(travel.from_lat, travel.from_long)
                    .ok_or("a travel starts at no postcode in coords")?,
                point(travel.to_lat, travel.to_long)
                    .ok_or("a travel ends at no postcode in coords")?,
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
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no service user", shift.id),
                                    ),
                                );
                            "a shift has no service user"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_availability",
            shifts.iter().map(|shift| Some(i64::from(shift.availability) + 1)).collect(),
        ),
        (
            "shifts_earliest_start",
            shifts
                .iter()
                .map(|shift| {
                    time(shift.earliest_start)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no earliest_start", shift.id),
                                    ),
                                );
                            "a shift has no earliest_start"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_latest_start",
            shifts
                .iter()
                .map(|shift| {
                    time(shift.latest_start)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no latest_start", shift.id),
                                    ),
                                );
                            "a shift has no latest_start"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_ideal_start",
            shifts.iter().map(|shift| time(shift.ideal_start)).collect(),
        ),
        (
            "shifts_permissioned_from",
            shifts.iter().map(|shift| time(shift.permissioned_from)).collect(),
        ),
        (
            "shifts_permissioned_to",
            shifts.iter().map(|shift| time(shift.permissioned_to)).collect(),
        ),
        (
            "shifts_duration_mins",
            shifts
                .iter()
                .map(|shift| {
                    time(shift.duration_mins)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no duration_mins", shift.id),
                                    ),
                                );
                            "a shift has no duration_mins"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_max_late_mins",
            shifts
                .iter()
                .map(|shift| {
                    rule(shift.max_late_mins)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no max_late_mins", shift.id),
                                    ),
                                );
                            "a shift has no max_late_mins"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_start_time",
            shifts.iter().map(|shift| time(shift.start_time)).collect(),
        ),
        (
            "shifts_weight",
            shifts
                .iter()
                .map(|shift| {
                    rule(shift.weight)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no weight", shift.id),
                                    ),
                                );
                            "a shift has no weight"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_max_early_leave_min",
            shifts
                .iter()
                .map(|shift| {
                    rule(shift.max_early_leave_min)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!(
                                            "shift {} has no max_early_leave_min", shift.id
                                        ),
                                    ),
                                );
                            "a shift has no max_early_leave_min"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_staffs_early_leave_count",
            shifts
                .iter()
                .map(|shift| {
                    rule(shift.staffs_early_leave_count)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!(
                                            "shift {} has no staffs_early_leave_count", shift.id
                                        ),
                                    ),
                                );
                            "a shift has no staffs_early_leave_count"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_gender",
            shifts
                .iter()
                .map(|shift| rule(shift.gender).map(|gender| gender + 1))
                .collect(),
        ),
        (
            "shifts_staff1_id",
            shifts
                .iter()
                .map(|shift| pinned(shift, 0))
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_staff2_id",
            shifts
                .iter()
                .map(|shift| pinned(shift, 1))
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_staffs_required",
            shifts
                .iter()
                .map(|shift| {
                    rule(shift.staffs_required)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("shift {} has no staffs_required", shift.id),
                                    ),
                                );
                            "a shift has no staffs_required"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "staffs_postcode",
            staffs.iter().map(|staff| home(*staff)).collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "staffs_gender",
            staffs
                .iter()
                .map(|staff| {
                    personals
                        .iter()
                        .find(|personal| personal.user_id == *staff)
                        .and_then(|personal| rule(personal.gender))
                        .map(|gender| gender + 1)
                })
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
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("staff {staff} has no transport"),
                                    ),
                                );
                            "a staff has no transport"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "staffs_break_mins",
            staffs
                .iter()
                .map(|staff| {
                    metas
                        .iter()
                        .find(|meta| meta.user_id == *staff)
                        .and_then(|meta| time(meta.break_mins))
                })
                .collect(),
        ),
        (
            "staffs_break_required_after_mins",
            staffs
                .iter()
                .map(|staff| {
                    metas
                        .iter()
                        .find(|meta| meta.user_id == *staff)
                        .and_then(|meta| time(meta.break_required_after_mins))
                })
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
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("staff {staff} has no availability"),
                                    ),
                                );
                            "a staff has no availability"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "service_users_postcode",
            service_users
                .iter()
                .map(|service_user| home(*service_user))
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "service_users_distinct_staff_per_day",
            service_users
                .iter()
                .map(|service_user| {
                    metas
                        .iter()
                        .find(|meta| meta.user_id == *service_user)
                        .and_then(|meta| rule(meta.distinct_staff_per_day))
                })
                .collect(),
        ),
        (
            "service_users_staff_call_per_day",
            service_users
                .iter()
                .map(|service_user| {
                    metas
                        .iter()
                        .find(|meta| meta.user_id == *service_user)
                        .and_then(|meta| rule(meta.staff_call_per_day))
                })
                .collect(),
        ),
        (
            "whitelists_staff_id",
            whitelisted.iter().map(|(staff, _, _)| Some(*staff)).collect(),
        ),
        ("whitelists_b_id", whitelisted.iter().map(|(_, b, _)| Some(*b)).collect()),
        (
            "whitelists_b_kind",
            whitelisted.iter().map(|(_, _, b_kind)| Some(*b_kind)).collect(),
        ),
        ("holidays_staff_id", away.iter().map(|(staff, _, _)| Some(*staff)).collect()),
        (
            "holidays_availability",
            away.iter().map(|(_, availability, _)| Some(*availability)).collect(),
        ),
        ("holidays_is_on", away.iter().map(|(_, _, is_on)| Some(*is_on)).collect()),
        ("travels_from", routes.iter().map(|(from, _)| Some(*from)).collect()),
        ("travels_to", routes.iter().map(|(_, to)| Some(*to)).collect()),
        (
            "travels_transport",
            travels.iter().map(|travel| Some(i64::from(travel.transport) + 1)).collect(),
        ),
        (
            "travels_travel_mins",
            travels.iter().map(|travel| Some(i64::from(travel.travel_mins))).collect(),
        ),
        (
            "travels_departure_time",
            travels
                .iter()
                .map(|travel| {
                    travel
                        .departure_time()
                        .map(|time| time.rem_euclid(24 * 60 * 60) / 60)
                })
                .collect(),
        ),
    ]);
    let scalars = std::collections::BTreeMap::from([
        ("weight_min_same_client_gap_mins", weight.weight_min_same_client_gap_mins),
        ("weight_penalty_partial_double_up", weight.weight_penalty_partial_double_up),
        (
            "weight_penalty_per_minute_early_leave",
            weight.weight_penalty_per_minute_early_leave,
        ),
        ("weight_penalty_per_minute_late", weight.weight_penalty_per_minute_late),
        (
            "weight_penalty_per_minute_permissioned_stretch",
            weight.weight_penalty_per_minute_permissioned_stretch,
        ),
        (
            "weight_penalty_per_minute_start_moved",
            weight.weight_penalty_per_minute_start_moved,
        ),
        ("weight_penalty_per_minute_travel", weight.weight_penalty_per_minute_travel),
        ("weight_penalty_per_taxi_journey", weight.weight_penalty_per_taxi_journey),
        ("weight_penalty_uncovered_visit", weight.weight_penalty_uncovered_visit),
    ]);
    let model = std::env::temp_dir().join("solve.mzn");
    std::fs::write(&model, include_str!("solve.mzn"))
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "solve.mzn could not be written"
        })?;
    let data = std::env::temp_dir().join("solve.dzn");
    std::fs::write(
            &data,
            lists
                .iter()
                .map(|(name, values)| {
                    format!(
                        "{name} = [{}];\n", values.iter().map(| value | value.as_ref()
                        .map_or("<>".to_string(), i64::to_string)).collect::< Vec < _ >>
                        ().join(", ")
                    )
                })
                .chain(
                    scalars.iter().map(|(name, value)| format!("{name} = {value};\n")),
                )
                .collect::<String>(),
        )
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "solve.dzn could not be written"
        })?;
    let solved = tokio::process::Command::new("minizinc")
        .args(["--solver", "cp-sat"])
        .arg("--time-limit")
        .arg((i64::from(weight_solver_max_seconds) * 1000).to_string())
        .arg("--parallel")
        .arg(weight_solver_workers.to_string())
        .arg(&model)
        .arg(&data)
        .output()
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "minizinc could not be run"
        })?;
    if !solved.status.success() {
        tracing::Span::current()
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "minizinc exited {}: {}", solved.status,
                        String::from_utf8_lossy(& solved.stderr)
                    ),
                ),
            );
        return Err("minizinc failed");
    }
    let stdout = String::from_utf8(solved.stdout)
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "minizinc wrote output that is not utf8"
        })?;
    let numbers = stdout
        .rsplit("----------")
        .nth(1)
        .ok_or_else(|| {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!("minizinc found no rota: {stdout}"),
                    ),
                );
            "minizinc found no rota"
        })?
        .split_whitespace()
        .map(str::parse::<i64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "minizinc wrote a rota that is not numbers"
        })?;
    let penalty = numbers
        .first()
        .ok_or_else(|| {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!("minizinc found no rota: {stdout}"),
                    ),
                );
            "minizinc found no rota"
        })?;
    tracing::info!(penalty);
    let placements = numbers[1..]
        .chunks_exact(3)
        .map(|placement| Ok((
            usize::try_from(placement[0])?,
            usize::try_from(placement[1])?,
            u32::try_from(placement[2])?,
        )))
        .collect::<Result<Vec<(usize, usize, u32)>, std::num::TryFromIntError>>()
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "minizinc placed a number out of range"
        })?;
    placements
        .iter()
        .map(|(placed, staff, minute)| {
            let shift = shifts
                .get(placed - 1)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!(
                                    "minizinc placed shift {placed} which is not in the list"
                                ),
                            ),
                        );
                    "minizinc placed a shift which is not in the list"
                })?;
            let staff = staffs
                .get(staff - 1)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!(
                                    "minizinc placed staff {staff} who is not in the list"
                                ),
                            ),
                        );
                    "minizinc placed a staff who is not in the list"
                })?;
            let duration_mins = time(shift.duration_mins)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!("shift {} has no duration_mins", shift.id),
                            ),
                        );
                    "a shift has no duration_mins"
                })?;
            Ok(
                match rota_shifts
                    .iter()
                    .find(|rota_shift| {
                        rota_shift.slot_id == shift.id && rota_shift.staff_id == *staff
                            && rota_shift.status == CareListShift::STATUS_TRUE
                    })
                {
                    Some(pinned_rota_shift) => *pinned_rota_shift,
                    None => {
                        let mut rota_shift: CareListShift = unsafe {
                            std::mem::zeroed()
                        };
                        rota_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                        rota_shift.rota_id = rota_id;
                        rota_shift.staff_id = *staff;
                        rota_shift.slot_id = shift.id;
                        rota_shift.start_time = minute * 60;
                        rota_shift.end_time = (minute
                            + u32::try_from(duration_mins)
                                .map_err(|error| {
                                    tracing::Span::current()
                                        .record("message", tracing::field::display(&error));
                                    "a shift's duration_mins is out of range"
                                })?) * 60 % (24 * 60 * 60);
                        rota_shift.status = CareListShift::STATUS_FALSE;
                        rota_shift
                    }
                },
            )
        })
        .collect()
}
