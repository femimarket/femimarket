use db_service::DbService;
use db_service::surreal::SurrealDbService;

use crate::shifts::Shift;
use crate::shifts::put::status::ShiftPutStatus;

pub(crate) async fn status(
    db: &surrealdb::Surreal<surrealdb::engine::any::Any>,
    db_service: &SurrealDbService,
    id: i64,
    updated_by: i64,
    body: ShiftPutStatus,
) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Shift>("shifts", id).await? {
        Some(stored) => {
            let shift = db_service
                .update_with_id(
                    "shifts",
                    Shift {
                        status: body.status,
                        reason: body.reason,
                        updated_by,
                        updated_at: chrono::Utc::now(),
                        ..stored
                    },
                )
                .await?;
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}
