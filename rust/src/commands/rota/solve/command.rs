use geo_service::postcodes::Postcode;
use travel_service::travel::Travel;
use crate::user::User;

use crate::care::bans::Ban;
use crate::care::holidays::Holiday;
use crate::care::shifts::Shift;
use crate::care::weights::Weight;
use crate::care::whitelists::Whitelist;

pub async fn rota(
    shifts: Vec<Shift>,
    users: Vec<User>,
    whitelists: Vec<Whitelist>,
    bans: Vec<Ban>,
    holidays: Vec<Holiday>,
    travels: Vec<Travel>,
    coords: Vec<Postcode>,
    weights: Vec<Weight>,
) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let staffs = users
        .iter()
        .filter(|user| whitelists.iter().any(|whitelist| user.id == whitelist.staff_id))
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
        &bans,
        &holidays,
        &travels,
        &coords,
        &weights,
    )
    .await?;
    solved.iter().for_each(|shift| {
        tracing::info!(
            shift = shift.id,
            staff1_id = ?shift.staff1_id,
            staff2_id = ?shift.staff2_id,
            start_time = ?shift.start_time,
            end_time = ?shift.end_time
        )
    });
    Ok(solved)
}
