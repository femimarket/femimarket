use crate::geo::list_geo::GeoListGeo;
use crate::travel::Travel;
use crate::user::list_user::UserListUser;

use crate::care::list_holiday::CareListHoliday;
use crate::care::list_shift::CareListShift;
use crate::care::list_weight::CareListWeight;
use crate::care::list_whitelist::CareListWhitelist;

pub async fn rota(
    shifts: Vec<CareListShift>,
    users: Vec<UserListUser>,
    whitelists: Vec<CareListWhitelist>,
    holidays: Vec<CareListHoliday>,
    travels: Vec<Travel>,
    coords: Vec<GeoListGeo>,
    weights: Vec<CareListWeight>,
) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let staffs = users
        .iter()
        .filter(|user| whitelists.iter().any(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && user.id == whitelist.staff_id))
        .cloned()
        .collect::<Vec<_>>();
    let service_users = users
        .iter()
        .filter(|user| shifts.iter().any(|shift| user.id == shift.service_user_id))
        .cloned()
        .collect::<Vec<_>>();
    let solved = super::solver::solver(
        &shifts,
        &staffs,
        &service_users,
        &whitelists,
        &holidays,
        &travels,
        &coords,
        &weights,
    )
    .await?;
    solved.iter().for_each(|shift| {
        tracing::info!(
            shift = shift.id,
            staff1_id = ?shift.staff1_id(),
            staff2_id = ?shift.staff2_id(),
            start_time = ?shift.start_time(),
            end_time = ?shift.end_time()
        )
    });
    Ok(solved)
}
