use super::*;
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
        Vec<TravelComputeJourneyDto>,
        Vec<GeoListGeo>,
        Vec<CareListWeight>,
    ),
    &'static str,
> {
    let same_postcode = |country: [u8; 2], postcode: [u8; 8], geo: &GeoListGeo| {
        geo.country == country
            && geo
                .postcode
                .iter()
                .filter(|byte| **byte != 0)
                .eq(
                    postcode
                        .iter()
                        .filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()),
                )
    };
    let mut found_org_links = unsafe {
        Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init()
    };
    let org_link_count = org_link_db_service
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |org_link: &UserListOrgLink| org_link.org_id == org_id,
            &mut found_org_links,
        )
        .await?;
    let org_links = found_org_links[..org_link_count]
        .iter()
        .map(|org_link| unsafe { org_link.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_shifts = unsafe {
        Box::<[std::mem::MaybeUninit<CareListSlot>; 1000]>::new_uninit().assume_init()
    };
    let shift_count = shift_db_service
        .filter1000(
            KIND_CARE_LIST_SLOT,
            |shift: &CareListSlot| {
                org_links
                    .iter()
                    .any(|org_link| {
                        org_link.b_kind == UserListOrgLink::B_KIND_SHIFT
                            && org_link.b_id == shift.id
                    })
                    && shift.availability & CareListSlot::MASK_AVAILABILITY_NOT_AVAILABLE
                        == 0 && availability & (1 << shift.availability) != 0
            },
            &mut found_shifts,
        )
        .await?;
    let shifts = found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_whitelists = unsafe {
        Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit()
            .assume_init()
    };
    let whitelist_count = whitelist_db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |whitelist: &CareListWhitelist| {
                org_links
                    .iter()
                    .any(|org_link| {
                        org_link.b_kind == UserListOrgLink::B_KIND_WHITELIST
                            && org_link.b_id == whitelist.id
                    })
                    && (whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT
                        && shifts.iter().any(|shift| shift.id == whitelist.b_id)
                        || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
            },
            &mut found_whitelists,
        )
        .await?;
    let whitelists = found_whitelists[..whitelist_count]
        .iter()
        .map(|whitelist| unsafe { whitelist.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_holidays = unsafe {
        Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init()
    };
    let holiday_count = holiday_db_service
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
    let mut found_rota_shifts = unsafe {
        Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init()
    };
    let rota_shift_count = rota_shift_db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |rota_shift: &CareListShift| {
                rota_shift.rota_id == rota_id
                    && shifts.iter().any(|shift| shift.id == rota_shift.slot_id)
            },
            &mut found_rota_shifts,
        )
        .await?;
    let rota_shifts = found_rota_shifts[..rota_shift_count]
        .iter()
        .map(|rota_shift| unsafe { rota_shift.assume_init_read() })
        .collect::<Vec<_>>();
    let users = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .map(|whitelist| whitelist.staff_id)
        .chain(shifts.iter().map(|shift| shift.user_id))
        .collect::<std::collections::BTreeSet<u64>>();
    let mut found_addresses = unsafe {
        Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init()
    };
    let address_count = address_db_service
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
    let personal_count = personal_db_service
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
    let mut found_metas = unsafe {
        Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init()
    };
    let meta_count = meta_db_service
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
                shifts.iter().find(|shift| shift.id == whitelist.b_id)?.user_id,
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
                    let shift_a = shifts
                        .iter()
                        .find(|shift| shift.id == whitelist_a.b_id)?;
                    let shift_b = shifts
                        .iter()
                        .find(|shift| shift.id == whitelist_b.b_id)?;
                    let from = place(shift_a.user_id)?;
                    let to = place(shift_b.user_id)?;
                    (from != to && shift_a.earliest_start != u16::MAX
                        && shift_a.duration_mins != u16::MAX
                        && shift_b.latest_start != u16::MAX
                        && i64::from(shift_a.earliest_start)
                            + i64::from(shift_a.duration_mins)
                            <= i64::from(shift_b.latest_start))
                        .then_some((from, to))
                }),
        )
        .collect();
    let mut found_weights = unsafe {
        Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init()
    };
    let weight_count = weight_db_service
        .limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights)
        .await?;
    let weights = found_weights[..weight_count]
        .iter()
        .map(|weight| unsafe { weight.assume_init_read() })
        .collect::<Vec<_>>();
    let mut found_geos = unsafe {
        Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init()
    };
    let geo_count = geo_db_service
        .filter1000(
            KIND_GEO_LIST_GEO,
            |geo: &GeoListGeo| {
                addresses
                    .iter()
                    .any(|address| same_postcode(address.country, address.postcode, geo))
            },
            &mut found_geos,
        )
        .await?;
    let coords = found_geos[..geo_count]
        .iter()
        .map(|geo| unsafe { geo.assume_init_read() })
        .collect::<Vec<_>>();
    if let Some(address) = addresses
        .iter()
        .find(|address| {
            address.postcode[0] != 0
                && !coords
                    .iter()
                    .any(|geo| same_postcode(address.country, address.postcode, geo))
        })
    {
        tracing::Span::current()
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "no postcode {} in {}", String::from_utf8_lossy(& address
                        .postcode).trim_end_matches('\0'), String::from_utf8_lossy(&
                        address.country)
                    ),
                ),
            );
        return Err("an address has a postcode geo does not have");
    }
    let travels = {
        let coords = &coords;
        futures::future::try_join_all(
                postcodes
                    .iter()
                    .map(|(from, to)| async move {
                        let from = coords
                            .iter()
                            .find(|geo| same_postcode(from.0, from.1, geo))
                            .ok_or_else(|| {
                                tracing::Span::current()
                                    .record(
                                        "message",
                                        tracing::field::display(
                                            format_args!(
                                                "no coords for postcode {}", String::from_utf8_lossy(& from
                                                .1)
                                            ),
                                        ),
                                    );
                                "a postcode has no coords"
                            })?;
                        let to = coords
                            .iter()
                            .find(|geo| same_postcode(to.0, to.1, geo))
                            .ok_or_else(|| {
                                tracing::Span::current()
                                    .record(
                                        "message",
                                        tracing::field::display(
                                            format_args!(
                                                "no coords for postcode {}", String::from_utf8_lossy(& to.1)
                                            ),
                                        ),
                                    );
                                "a postcode has no coords"
                            })?;
                        let mut travel_compute_journey_dto: TravelComputeJourneyDto = unsafe {
                            std::mem::zeroed()
                        };
                        travel_compute_journey_dto.from_lat = from.lat;
                        travel_compute_journey_dto.from_long = from.long;
                        travel_compute_journey_dto.to_lat = to.lat;
                        travel_compute_journey_dto.to_long = to.long;
                        crate::travel::compute_journey::handle::compute_journey(
                                motis_url,
                                travel_compute_journey_dto,
                            )
                            .await
                    }),
            )
            .await?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    };
    tracing::info!(
        org_links = org_links.len(), shifts = shifts.len(), whitelists = whitelists
        .len(), holidays = holidays.len(), rota_shifts = rota_shifts.len(), users = users
        .len(), addresses = addresses.len(), personals = personals.len(), metas = metas
        .len(), weights = weights.len(), postcodes = postcodes.len(), coords = coords
        .len(), travels = travels.len()
    );
    Ok((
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
    ))
}
