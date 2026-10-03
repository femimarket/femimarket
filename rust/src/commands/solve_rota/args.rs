use super::*;
pub async fn args(
    db_service: &impl DbService,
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
        Vec<CareListTravel>,
        Vec<CareListWeight>,
    ),
    &'static str,
> {
    let mut found_org_links = unsafe {
        Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init()
    };
    let slot_org_link_count = db_service
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |org_link: &UserListOrgLink| {
                org_link.org_id == org_id
                    && org_link.b_kind == UserListOrgLink::B_KIND_SHIFT
            },
            &mut found_org_links,
        )
        .await?;
    let slot_org_links = found_org_links[..slot_org_link_count]
        .iter()
        .map(|org_link| unsafe { org_link.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_slots = unsafe {
        Box::<[std::mem::MaybeUninit<CareListSlot>; 1000]>::new_uninit().assume_init()
    };
    let slot_count = db_service
        .filter1000(
            KIND_CARE_LIST_SLOT,
            |slot: &CareListSlot| {
                slot_org_links.iter().any(|org_link| org_link.b_id == slot.id)
                    && slot.availability & CareListSlot::MASK_AVAILABILITY_NOT_AVAILABLE
                        == 0 && availability & (1 << slot.availability) != 0
            },
            &mut found_slots,
        )
        .await?;
    let slots = found_slots[..slot_count]
        .iter()
        .map(|slot| unsafe { slot.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_metas = unsafe {
        Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init()
    };
    let available_meta_count = db_service
        .filter1000(
            KIND_USER_LIST_META,
            |meta: &UserListMeta| meta.availability & availability != 0,
            &mut found_metas,
        )
        .await?;
    let mut found_whitelists = unsafe {
        Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit()
            .assume_init()
    };
    let whitelist_count = db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |whitelist: &CareListWhitelist| {
                found_metas[..available_meta_count]
                    .iter()
                    .any(|meta| {
                        unsafe { meta.assume_init_ref() }.user_id == whitelist.staff_id
                    })
                    && (whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT
                        && slots.iter().any(|slot| slot.id == whitelist.b_id)
                        || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF
                            && found_metas[..available_meta_count]
                                .iter()
                                .any(|meta| {
                                    unsafe { meta.assume_init_ref() }.user_id == whitelist.b_id
                                }))
            },
            &mut found_whitelists,
        )
        .await?;
    let whitelist_org_link_count = db_service
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |org_link: &UserListOrgLink| {
                org_link.org_id == org_id
                    && org_link.b_kind == UserListOrgLink::B_KIND_WHITELIST
                    && found_whitelists[..whitelist_count]
                        .iter()
                        .any(|whitelist| {
                            unsafe { whitelist.assume_init_ref() }.id == org_link.b_id
                        })
            },
            &mut found_org_links,
        )
        .await?;
    let whitelist_org_links = found_org_links[..whitelist_org_link_count]
        .iter()
        .map(|org_link| unsafe { org_link.assume_init_read() })
        .collect::<Vec<_>>();
    let whitelists = found_whitelists[..whitelist_count]
        .iter()
        .map(|whitelist| unsafe { whitelist.assume_init_read() })
        .filter(|whitelist| {
            whitelist_org_links.iter().any(|org_link| org_link.b_id == whitelist.id)
        })
        .collect::<Vec<_>>();
    let mut found_holidays = unsafe {
        Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init()
    };
    let holiday_count = db_service
        .limit1000(KIND_CARE_LIST_HOLIDAY, &mut found_holidays)
        .await?;
    let holidays: Vec<CareListHoliday> = found_holidays[..holiday_count]
        .iter()
        .map(|holiday| unsafe { holiday.assume_init_read() })
        .filter(|holiday| {
            whitelists.iter().any(|whitelist| whitelist.staff_id == holiday.staff_id)
                && availability & (1 << holiday.availability) != 0
        })
        .collect();
    let mut found_shifts = unsafe {
        Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init()
    };
    let shift_count = db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| {
                shift.rota_id == rota_id
                    && slots.iter().any(|slot| slot.id == shift.slot_id)
            },
            &mut found_shifts,
        )
        .await?;
    let shifts = found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .collect::<Vec<_>>();
    let users = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .map(|whitelist| whitelist.staff_id)
        .chain(slots.iter().map(|slot| slot.user_id))
        .collect::<std::collections::BTreeSet<u64>>();
    let mut found_addresses = unsafe {
        Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init()
    };
    let address_count = db_service
        .filter1000(
            KIND_USER_LIST_ADDRESS,
            |address: &UserListAddress| users.contains(&address.user_id),
            &mut found_addresses,
        )
        .await?;
    let addresses = found_addresses[..address_count]
        .iter()
        .map(|address| unsafe { address.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_personals = unsafe {
        Box::<[std::mem::MaybeUninit<UserListPersonal>; 1000]>::new_uninit()
            .assume_init()
    };
    let personal_count = db_service
        .filter1000(
            KIND_USER_LIST_PERSONAL,
            |personal: &UserListPersonal| users.contains(&personal.user_id),
            &mut found_personals,
        )
        .await?;
    let personals = found_personals[..personal_count]
        .iter()
        .map(|personal| unsafe { personal.assume_init_read() })
        .collect::<Vec<_>>();
    let meta_count = db_service
        .filter1000(
            KIND_USER_LIST_META,
            |meta: &UserListMeta| users.contains(&meta.user_id),
            &mut found_metas,
        )
        .await?;
    let metas = found_metas[..meta_count]
        .iter()
        .map(|meta| unsafe { meta.assume_init_read() })
        .collect::<Vec<_>>();
    let place = |user_id: u64| {
        addresses
            .iter()
            .find(|address| address.user_id == user_id && address.postcode[0] != 0)
            .map(|address| (address.country, address.postcode))
    };
    let postcodes: std::collections::BTreeSet<
        (([u8; 2], [u8; 8]), ([u8; 2], [u8; 8])),
    > = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .filter_map(|whitelist| {
            let from = place(whitelist.staff_id)?;
            let to = place(
                slots.iter().find(|slot| slot.id == whitelist.b_id)?.user_id,
            )?;
            (from != to).then_some((from, to))
        })
        .chain(
            whitelists
                .iter()
                .filter(|whitelist_a| {
                    whitelist_a.b_kind == CareListWhitelist::B_KIND_SHIFT
                })
                .flat_map(|whitelist_a| {
                    whitelists
                        .iter()
                        .filter(move |whitelist_b| {
                            whitelist_b.b_kind == CareListWhitelist::B_KIND_SHIFT
                                && whitelist_b.staff_id == whitelist_a.staff_id
                        })
                        .map(move |whitelist_b| (whitelist_a, whitelist_b))
                })
                .filter_map(|(whitelist_a, whitelist_b)| {
                    let slot_a = slots.iter().find(|slot| slot.id == whitelist_a.b_id)?;
                    let slot_b = slots.iter().find(|slot| slot.id == whitelist_b.b_id)?;
                    let from = place(slot_a.user_id)?;
                    let to = place(slot_b.user_id)?;
                    (from != to && slot_a.earliest_start != 0
                        && slot_a.duration_mins != 0 && slot_b.latest_start != 0
                        && i64::from(slot_a.earliest_start)
                            + i64::from(slot_a.duration_mins)
                            <= i64::from(slot_b.latest_start))
                        .then_some((from, to))
                }),
        )
        .collect();
    let mut found_weights = unsafe {
        Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init()
    };
    let weight_count = db_service
        .limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights)
        .await?;
    let weights = found_weights[..weight_count]
        .iter()
        .map(|weight| unsafe { weight.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_travels = unsafe {
        Box::<[std::mem::MaybeUninit<CareListTravel>; 1000]>::new_uninit().assume_init()
    };
    let mut travels = Vec::with_capacity(postcodes.len());
    for (from, to) in &postcodes {
        let travel_count = db_service
            .filter1000(
                KIND_CARE_LIST_TRAVEL,
                |travel: &CareListTravel| {
                    place(travel.from_user_id) == Some(*from)
                        && place(travel.to_user_id) == Some(*to)
                },
                &mut found_travels,
            )
            .await?;
        if travel_count == 0 {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "no travel row from postcode {} to {}",
                            String::from_utf8_lossy(& from.1).trim_end_matches('\0'),
                            String::from_utf8_lossy(& to.1).trim_end_matches('\0')
                        ),
                    ),
                );
            return Err("a pair of postcodes has no travel row");
        }
        travels.push(unsafe { found_travels[0].assume_init_read() });
    }
    tracing::info!(
        slot_org_links = slot_org_links.len(), whitelist_org_links = whitelist_org_links
        .len(), slots = slots.len(), whitelists = whitelists.len(), holidays = holidays
        .len(), shifts = shifts.len(), users = users.len(), addresses = addresses.len(),
        personals = personals.len(), metas = metas.len(), weights = weights.len(),
        postcodes = postcodes.len(), travels = travels.len()
    );
    Ok((
        slots,
        whitelists,
        holidays,
        shifts,
        addresses,
        personals,
        metas,
        travels,
        weights,
    ))
}
