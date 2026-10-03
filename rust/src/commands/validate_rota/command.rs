use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    save: u8,
    shifts: &[CareListShift],
) -> Result<Option<CareListRota>, &'static str> {
    let mut chan_contact_seconds = 0;
    for shift in shifts {
        if SERVICE_USERS.chan.slots.iter().any(|slot| slot.id == shift.slot_id) {
            chan_contact_seconds
                += shift
                    .end_time
                    .checked_sub(shift.start_time)
                    .ok_or_else(|| {
                        tracing::Span::current()
                            .record(
                                "message",
                                tracing::field::display(
                                    format_args!(
                                        "the shift of slot {} starts at {} and ends at {}", shift
                                        .slot_id, shift.start_time, shift.end_time
                                    ),
                                ),
                            );
                        "INVALID_SHIFT_TIME: start_time must be strictly before end_time"
                    })?
                    .saturating_sub(MAX_LATE_SECONDS);
        }
    }
    if chan_contact_seconds < CHAN_CONTACT_SECONDS {
        tracing::Span::current()
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "chan's contact time is {chan_contact_seconds} seconds with 15 minutes taken off each shift, fewer than {CHAN_CONTACT_SECONDS}"
                    ),
                ),
            );
        return Err(
            "CHAN_CONTACT_TIME: chan's contact time must be at least 9 hours, with 15 minutes taken off each shift",
        );
    }
    for shift in shifts {
        let slot = SERVICE_USER_LIST
            .iter()
            .flat_map(|service_user| service_user.slots)
            .find(|slot| slot.id == shift.slot_id)
            .ok_or_else(|| {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!(
                                "slot {} of staff {} is no service user's slot", shift
                                .slot_id, shift.staff_id
                            ),
                        ),
                    );
                "UNKNOWN_SLOT: slot_id is not a slot of any service user"
            })?;
        if shift.start_time < u32::from(slot.earliest_start) * 60 {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "staff {} starts slot {} at {} seconds, its earliest start is minute {}",
                            shift.staff_id, shift.slot_id, shift.start_time, slot
                            .earliest_start
                        ),
                    ),
                );
            return Err("EARLY_SHIFT: start_time is before the slot's earliest start");
        }
        if shift.start_time > u32::from(slot.latest_start) * 60 + MAX_LATE_SECONDS {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "staff {} starts slot {} at {} seconds, its latest start is minute {}",
                            shift.staff_id, shift.slot_id, shift.start_time, slot
                            .latest_start
                        ),
                    ),
                );
            return Err(
                "LATE_SHIFT: start_time is more than 15 minutes after the slot's latest start",
            );
        }
    }
    for shift in shifts {
        let service_user = SERVICE_USER_LIST
            .iter()
            .find(|service_user| {
                service_user.slots.iter().any(|slot| slot.id == shift.slot_id)
            })
            .ok_or_else(|| {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!(
                                "slot {} of staff {} is no service user's slot", shift
                                .slot_id, shift.staff_id
                            ),
                        ),
                    );
                "UNKNOWN_SLOT: slot_id is not a slot of any service user"
            })?;
        let (_, whitelist) = STAFF_WHITELISTS
            .iter()
            .find(|(staff_id, _)| *staff_id == shift.staff_id)
            .ok_or_else(|| {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!(
                                "staff {} of slot {} is no carer", shift.staff_id, shift
                                .slot_id
                            ),
                        ),
                    );
                "UNKNOWN_STAFF: staff_id is not a carer"
            })?;
        if !whitelist.contains(&service_user.id) && !whitelist.contains(&shift.slot_id) {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "staff {} is not whitelisted for slot {} of service user {}",
                            shift.staff_id, shift.slot_id, service_user.id
                        ),
                    ),
                );
            return Err("WHITELIST_SLOT: the carer is not permitted on this slot");
        }
        for other in shifts {
            if other.slot_id == shift.slot_id && other.staff_id != shift.staff_id
                && !STAFF_WHITELISTS
                    .iter()
                    .any(|(staff_id, whitelist)| {
                        (*staff_id == shift.staff_id
                            && whitelist.contains(&other.staff_id))
                            || (*staff_id == other.staff_id
                                && whitelist.contains(&shift.staff_id))
                    })
            {
                tracing::Span::current()
                    .record(
                        "message",
                        tracing::field::display(
                            format_args!(
                                "staff {} and staff {} are not whitelisted together on slot {}",
                                shift.staff_id, other.staff_id, shift.slot_id
                            ),
                        ),
                    );
                return Err(
                    "WHITELIST_STAFF: two carers on one slot are not permitted to work together",
                );
            }
        }
    }
    if save != CareValidateRotaDto::SAVE_TRUE {
        return Ok(None);
    }
    let mut body: CareListRota = unsafe { std::mem::zeroed() };
    body.user_id = user_id;
    body.timestamp = (chrono::Utc::now() + chrono::TimeDelta::hours(24))
        .timestamp_millis() as u64;
    let care_list_rota = crate::care::list_rota::handle::post_list_rota(db_service, body)
        .await?;
    for shift in shifts {
        let next_id = db_service.next_id().await;
        let mut care_list_shift = *shift;
        care_list_shift.id = next_id.id();
        care_list_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
        care_list_shift.rota_id = care_list_rota.id;
        db_service
            .create_with_id(unsafe {
                std::slice::from_raw_parts(
                    (&care_list_shift as *const CareListShift) as *const u8,
                    std::mem::size_of::<CareListShift>(),
                )
            })
            .await?;
        next_id.commit();
    }
    Ok(Some(care_list_rota))
}
