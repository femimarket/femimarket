use super::*;
pub async fn command(
    rota_id: u64,
    slots: Vec<CareListSlot>,
    whitelists: Vec<CareListWhitelist>,
    holidays: Vec<CareListHoliday>,
    shifts: Vec<CareListShift>,
    addresses: Vec<UserListAddress>,
    personals: Vec<UserListPersonal>,
    metas: Vec<UserListMeta>,
    travels: Vec<CareListTravel>,
    weights: Vec<CareListWeight>,
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListShift>, &'static str> {
    let staffs = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .map(|whitelist| whitelist.staff_id)
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect::<Vec<_>>();
    let service_users = slots
        .iter()
        .map(|slot| slot.user_id)
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect::<Vec<_>>();
    let solved = solver(
            rota_id,
            &slots,
            &staffs,
            &service_users,
            &whitelists,
            &holidays,
            &shifts,
            &addresses,
            &personals,
            &metas,
            &travels,
            &weights,
            weight_solver_max_seconds,
            weight_solver_workers,
        )
        .await?;
    solved
        .iter()
        .for_each(|shift| {
            tracing::info!(
                slot = shift.slot_id, staff = shift.staff_id, start_time = shift
                .start_time, end_time = shift.end_time, status = shift.status
            )
        });
    Ok(solved)
}
