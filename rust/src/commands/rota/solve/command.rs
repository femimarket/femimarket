use crate::geo::list_geo::GeoListGeo;
use crate::travel::Travel;
use crate::user::list_address::UserListAddress;
use crate::user::list_meta::UserListMeta;
use crate::user::list_personal::UserListPersonal;

use crate::care::list_holiday::CareListHoliday;
use crate::care::list_rota_shift::CareListRotaShift;
use crate::care::list_shift::CareListShift;
use crate::care::list_weight::CareListWeight;
use crate::care::list_whitelist::CareListWhitelist;

pub async fn rota(
    rota_id: u64,
    shifts: Vec<CareListShift>,
    whitelists: Vec<CareListWhitelist>,
    holidays: Vec<CareListHoliday>,
    rota_shifts: Vec<CareListRotaShift>,
    addresses: Vec<UserListAddress>,
    personals: Vec<UserListPersonal>,
    metas: Vec<UserListMeta>,
    travels: Vec<Travel>,
    coords: Vec<GeoListGeo>,
    weights: Vec<CareListWeight>,
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    let staffs = whitelists
        .iter()
        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
        .map(|whitelist| whitelist.staff_id)
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect::<Vec<_>>();
    let service_users = shifts.iter().map(|shift| shift.user_id).collect::<std::collections::BTreeSet<u64>>().into_iter().collect::<Vec<_>>();
    let solved = super::solver::solver(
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
    solved.iter().for_each(|rota_shift| {
        tracing::info!(
            shift = rota_shift.shift_id,
            staff = rota_shift.staff_id,
            start_time = rota_shift.start_time,
            end_time = rota_shift.end_time,
            status = rota_shift.status
        )
    });
    Ok(solved)
}
