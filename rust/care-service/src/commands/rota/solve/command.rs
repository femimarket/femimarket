use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::shifts::Shift;
use crate::users::Availability;

pub async fn rota(
    db_service: &impl DbService,
    geo_database_url: &str,
    motis_url: &str,
    parent_id: i64,
    availability: Vec<Availability>,
) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let (shifts, staffs, service_users, whitelists, prefers, bans, holidays, travels, coords, weights) =
        super::args::args(db_service, geo_database_url, motis_url, parent_id, availability).await?;
    let solved = super::solver::solver(
        &shifts,
        &staffs,
        &service_users,
        &whitelists,
        &prefers,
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
