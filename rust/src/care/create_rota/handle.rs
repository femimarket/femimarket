use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::create_rota::CareCreateRota;
use crate::care::rota::Rota;

pub(crate) async fn create_rota(
    db_service: &impl DbService,
    id_service: &mut impl IdService,
    user_id: i64,
    body: CareCreateRota,
) -> Result<Option<Rota>, Box<dyn std::error::Error + Send + Sync>> {
    let id = id_service.next_id().await?;
    let now = chrono::Utc::now();
    let rota = db_service
        .create_with_id::<Rota>(serde_json::json!({
            "id": id,
            "wall_seconds": null,
            "note": body.note,
            "user_id": user_id,
            "created_at": now,
        }))
        .await?;
    id_service.commit_id().await?;
    Ok(Some(rota))
}
