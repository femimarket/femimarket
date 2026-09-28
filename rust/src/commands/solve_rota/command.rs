use super::*;
pub async fn command(
    rota_id: u64,
    shifts: Vec<CareListSlot>,
    whitelists: Vec<CareListWhitelist>,
    holidays: Vec<CareListHoliday>,
    rota_shifts: Vec<CareListShift>,
    addresses: Vec<UserListAddress>,
    personals: Vec<UserListPersonal>,
    metas: Vec<UserListMeta>,
    travels: Vec<TravelComputeJourneyDto>,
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
    let service_users = shifts
        .iter()
        .map(|shift| shift.user_id)
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect::<Vec<_>>();
    let solved = solver(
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
    solved
        .iter()
        .for_each(|rota_shift| {
            tracing::info!(
                shift = rota_shift.slot_id, staff = rota_shift.staff_id, start_time =
                rota_shift.start_time, end_time = rota_shift.end_time, status =
                rota_shift.status
            )
        });
    Ok(solved)
}
