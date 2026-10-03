use crate::db_service::DbService;
use crate::care::list_shift::CareListShift;
pub(crate) async fn solve_rota(
    db_service: &impl DbService,
    org_id: u64,
    rota_id: u64,
    availability: u64,
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<Vec<CareListShift>, &'static str> {
    let (
        slots,
        whitelists,
        holidays,
        shifts,
        addresses,
        personals,
        metas,
        travels,
        weights,
    ) = crate::commands::solve_rota::args(db_service, org_id, rota_id, availability)
        .await?;
    crate::commands::solve_rota::command(
            rota_id,
            slots,
            whitelists,
            holidays,
            shifts,
            addresses,
            personals,
            metas,
            travels,
            weights,
            weight_solver_max_seconds,
            weight_solver_workers,
        )
        .await
}
