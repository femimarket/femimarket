use crate::db_service::DbService;

use crate::care::list_shift::CareListShift;

pub(crate) async fn solve_rota(
    shift_db_service: &impl DbService,
    whitelist_db_service: &impl DbService,
    holiday_db_service: &impl DbService,
    user_db_service: &impl DbService,
    weight_db_service: &impl DbService,
    geo_db_service: &impl DbService,
    motis_url: &str,
    company_id: u64,
    availability: Vec<u8>,
) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let (shifts, users, whitelists, holidays, travels, coords, weights) = crate::commands::rota::solve::args::args(
        shift_db_service,
        whitelist_db_service,
        holiday_db_service,
        user_db_service,
        weight_db_service,
        geo_db_service,
        motis_url,
        company_id,
        availability,
    )
    .await?;
    crate::commands::rota::solve::command::rota(shifts, users, whitelists, holidays, travels, coords, weights).await
}
