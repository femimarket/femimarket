use db_service::DbService;

use crate::rota::put::solve::RotaPutSolve;
use crate::rota::Rota;
use crate::shifts::{Shift, Status};

pub(crate) async fn solve(
    db_service: &impl DbService,
    geo_database_url: &str,
    motis_url: &str,
    id: i64,
    company_id: i64,
    updated_by: i64,
    body: RotaPutSolve,
) -> Result<Option<Rota>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Rota>(id).await? {
        Some(stored) => {
            let started = std::time::Instant::now();
            let solved = crate::commands::rota::solve::command::rota(db_service, geo_database_url, motis_url, company_id, body.availability).await?;
            let wall_seconds = started.elapsed().as_secs_f64();
            for shift in solved.into_iter().filter(|shift| shift.staff1_id.is_some() || shift.staff2_id.is_some()) {
                db_service
                    .update_with_id(Shift { status: Status::Proposed, updated_by, updated_at: chrono::Utc::now(), ..shift })
                    .await?;
            }
            let rota = db_service.update_with_id(Rota { wall_seconds: Some(wall_seconds), ..stored }).await?;
            Ok(Some(rota))
        }
        None => Ok(None),
    }
}
