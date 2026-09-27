use crate::db_service::DbService;
use crate::care::list_shift::CareListShift;
use crate::care::solve_rota::CareSolveRotaDto;
pub(crate) async fn solve_rota(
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
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListShift>, &'static str> {
    let (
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
    ) = CareSolveRotaDto::args(
            shift_db_service,
            whitelist_db_service,
            holiday_db_service,
            rota_shift_db_service,
            org_link_db_service,
            address_db_service,
            personal_db_service,
            meta_db_service,
            weight_db_service,
            geo_db_service,
            motis_url,
            org_id,
            rota_id,
            availability,
        )
        .await?;
    CareSolveRotaDto::rota(
            rota_id,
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
            weight_solver_max_seconds,
            weight_solver_workers,
        )
        .await
}
