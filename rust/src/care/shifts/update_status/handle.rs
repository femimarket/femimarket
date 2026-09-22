use crate::db_service::DbService;

use crate::care::shifts::Shift;
use crate::care::shifts::update_status::ShiftUpdateStatus;

pub(crate) async fn update_status(
    db_service: &impl DbService,
    id: i64,
    updated_by: i64,
    body: ShiftUpdateStatus,
) -> Result<Option<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Shift>(id).await? {
        Some(stored) => {
            let shift = db_service
                .update_with_id(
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
