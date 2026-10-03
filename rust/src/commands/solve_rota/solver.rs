use super::*;
pub async fn solver(
    rota_id: u64,
    slots: &[CareListSlot],
    staffs: &[u64],
    service_users: &[u64],
    whitelists: &[CareListWhitelist],
    holidays: &[CareListHoliday],
    shifts: &[CareListShift],
    addresses: &[UserListAddress],
    personals: &[UserListPersonal],
    metas: &[UserListMeta],
    travels: &[CareListTravel],
    weights: &[CareListWeight],
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListShift>, &'static str> {
    let weight = weights.first().ok_or("weights has no row")?;
    let time = |value: u16| (value != 0).then(|| i64::from(value));
    let rule = |value: u8| (value != 0).then(|| i64::from(value));
    let staff_position = |id: u64| {
        staffs.iter().position(|staff| *staff == id).map(|position| position as i64 + 1)
    };
    let slot_position = |id: u64| {
        slots.iter().position(|slot| slot.id == id).map(|position| position as i64 + 1)
    };
    let places = addresses
        .iter()
        .filter(|address| address.postcode[0] != 0)
        .map(|address| (address.country, address.postcode))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let point = |user_id: u64| {
        addresses
            .iter()
            .find(|address| address.user_id == user_id && address.postcode[0] != 0)
            .and_then(|address| {
                places
                    .iter()
                    .position(|place| *place == (address.country, address.postcode))
            })
            .map(|position| position as i64 + 1)
            .ok_or_else(|| {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!("user {user_id} has no postcode"),
                        ),
                    );
                "a user has no postcode"
            })
    };
    let home = |user_id: u64| point(user_id).map(Some);
    let pinned = |slot: &CareListSlot, nth: usize| {
        shifts
            .iter()
            .filter(|shift| {
                shift.slot_id == slot.id && shift.status == CareListShift::STATUS_TRUE
            })
            .nth(nth)
            .map(|shift| {
                staff_position(shift.staff_id)
                    .ok_or_else(|| {
                        tracing::Span::current()
                            .record(
                                "message",
                                tracing::field::display(
                                    format_args!(
                                        "a shift of slot {} pins staff {} who is not whitelisted",
                                        slot.id, shift.staff_id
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
            slot_position(whitelist.b_id)?,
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
    let legs = travels
        .iter()
        .map(|travel| {
            let from = point(travel.from_user_id)?;
            let to = point(travel.to_user_id)?;
            Ok(
                [
                    (TRANSPORT_CAR1, travel.car),
                    (TRANSPORT_SCOOTER0, travel.car),
                    (TRANSPORT_BIKE0, travel.bike),
                    (UserListMeta::TRANSPORT_PUBLIC, travel.walk),
                    (UserListMeta::TRANSPORT_PUBLIC, travel.transit),
                ]
                    .into_iter()
                    .filter(|(_, mins)| *mins != 0)
                    .map(move |(transport, mins)| (
                        from,
                        to,
                        i64::from(transport) + 1,
                        i64::from(mins),
                    ))
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Result<Vec<_>, &str>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let lists = std::collections::BTreeMap::from([
        (
            "slots_service_user_id",
            slots
                .iter()
                .map(|slot| {
                    service_users
                        .iter()
                        .position(|service_user| *service_user == slot.user_id)
                        .map(|position| Some(position as i64 + 1))
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no service user", slot.id),
                                    ),
                                );
                            "a slot has no service user"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "slots_availability",
            slots.iter().map(|slot| Some(i64::from(slot.availability) + 1)).collect(),
        ),
        (
            "slots_earliest_start",
            slots
                .iter()
                .map(|slot| {
                    time(slot.earliest_start)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no earliest_start", slot.id),
                                    ),
                                );
                            "a slot has no earliest_start"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "slots_latest_start",
            slots
                .iter()
                .map(|slot| {
                    time(slot.latest_start)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no latest_start", slot.id),
                                    ),
                                );
                            "a slot has no latest_start"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        ("slots_ideal_start", slots.iter().map(|slot| time(slot.ideal_start)).collect()),
        (
            "slots_permissioned_from",
            slots.iter().map(|slot| time(slot.permissioned_from)).collect(),
        ),
        (
            "slots_permissioned_to",
            slots.iter().map(|slot| time(slot.permissioned_to)).collect(),
        ),
        (
            "slots_duration_mins",
            slots
                .iter()
                .map(|slot| {
                    time(slot.duration_mins)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no duration_mins", slot.id),
                                    ),
                                );
                            "a slot has no duration_mins"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "slots_max_late_mins",
            slots.iter().map(|slot| Some(i64::from(slot.max_late_mins))).collect(),
        ),
        (
            "shifts_start_time",
            slots
                .iter()
                .map(|slot| {
                    shifts
                        .iter()
                        .find(|shift| {
                            shift.slot_id == slot.id
                                && shift.status == CareListShift::STATUS_TRUE
                        })
                        .map(|shift| i64::from(shift.start_time / 60))
                })
                .collect(),
        ),
        (
            "slots_weight",
            slots
                .iter()
                .map(|slot| {
                    rule(slot.weight)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no weight", slot.id),
                                    ),
                                );
                            "a slot has no weight"
                        })
                })
                .collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "slots_max_early_leave_min",
            slots.iter().map(|slot| Some(i64::from(slot.max_early_leave_min))).collect(),
        ),
        (
            "slots_staffs_early_leave_count",
            slots
                .iter()
                .map(|slot| Some(i64::from(slot.staffs_early_leave_count)))
                .collect(),
        ),
        (
            "slots_gender",
            slots.iter().map(|slot| Some(i64::from(slot.gender) + 1)).collect(),
        ),
        (
            "shifts_staff1_id",
            slots.iter().map(|slot| pinned(slot, 0)).collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "shifts_staff2_id",
            slots.iter().map(|slot| pinned(slot, 1)).collect::<Result<Vec<_>, &str>>()?,
        ),
        (
            "slots_staffs_required",
            slots
                .iter()
                .map(|slot| {
                    rule(slot.staffs_required)
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current()
                                .record(
                                    "message",
                                    tracing::field::display(
                                        format_args!("slot {} has no staffs_required", slot.id),
                                    ),
                                );
                            "a slot has no staffs_required"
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
                        .map(|personal| i64::from(personal.gender) + 1)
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
                        .map(|meta| Some(i64::from(meta.transport) + 1))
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
        ("travels_from", legs.iter().map(|(from, _, _, _)| Some(*from)).collect()),
        ("travels_to", legs.iter().map(|(_, to, _, _)| Some(*to)).collect()),
        (
            "travels_transport",
            legs.iter().map(|(_, _, transport, _)| Some(*transport)).collect(),
        ),
        (
            "travels_travel_mins",
            legs.iter().map(|(_, _, _, mins)| Some(*mins)).collect(),
        ),
        ("travels_departure_time", legs.iter().map(|_| None).collect()),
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
        .arg("--intermediate-solutions")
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
            let slot = slots
                .get(placed - 1)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!(
                                    "minizinc placed slot {placed} which is not in the list"
                                ),
                            ),
                        );
                    "minizinc placed a slot which is not in the list"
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
            let duration_mins = time(slot.duration_mins)
                .ok_or_else(|| {
                    tracing::Span::current()
                        .record(
                            "message",
                            tracing::field::display(
                                format_args!("slot {} has no duration_mins", slot.id),
                            ),
                        );
                    "a slot has no duration_mins"
                })?;
            Ok(
                match shifts
                    .iter()
                    .find(|shift| {
                        shift.slot_id == slot.id && shift.staff_id == *staff
                            && shift.status == CareListShift::STATUS_TRUE
                    })
                {
                    Some(pinned_shift) => *pinned_shift,
                    None => {
                        let mut shift: CareListShift = unsafe { std::mem::zeroed() };
                        shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                        shift.rota_id = rota_id;
                        shift.staff_id = *staff;
                        shift.slot_id = slot.id;
                        shift.start_time = minute * 60;
                        shift.end_time = (minute
                            + u32::try_from(duration_mins)
                                .map_err(|error| {
                                    tracing::Span::current()
                                        .record("message", tracing::field::display(&error));
                                    "a slot's duration_mins is out of range"
                                })?) * 60 % (24 * 60 * 60);
                        shift.status = CareListShift::STATUS_FALSE;
                        shift
                    }
                },
            )
        })
        .collect()
}
