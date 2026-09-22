use crate::care::shifts::Shift;
use crate::care::solve_rota::CareSolveRota;

pub(crate) async fn solve_rota(body: CareSolveRota) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    crate::commands::rota::solve::command::rota(
        body.shifts,
        body.users,
        body.whitelists,
        body.bans,
        body.holidays,
        body.travels,
        body.coords,
        body.weights,
    )
    .await
}
