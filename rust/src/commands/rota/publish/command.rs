use crate::db_service::DbService;

use crate::care::assigned_to::AssignedTo;
use crate::care::rota::Rota;
use crate::care::list_shifts::Shift;
use crate::edges::Edge;

pub async fn publish(
    db_service: &impl DbService,
    user_id: i64,
    wall_seconds: Option<f64>,
    note: String,
    shifts: &[Shift],
) -> Result<Rota, Box<dyn std::error::Error + Send + Sync>> {
    let now = chrono::Utc::now();
    let rota = db_service
        .create_with_id::<Rota>(serde_json::json!({
            "wall_seconds": wall_seconds,
            "note": note,
            "user_id": user_id,
            "created_at": now,
        }))
        .await?;
    for (shift, staff_id) in shifts
        .iter()
        .flat_map(|shift| [shift.staff1_id, shift.staff2_id].into_iter().flatten().map(move |staff_id| (shift, staff_id)))
    {
        db_service
            .link_once(staff_id, "assigned_to", shift.id, AssignedTo {
                id: 0,
                start_time: shift.start_time.ok_or_else(|| format!("shift {} has staff but no start_time", shift.id))?,
                end_time: shift.end_time.ok_or_else(|| format!("shift {} has staff but no end_time", shift.id))?,
            })
            .await?;
    }
    tracing::info!(rota = rota.id);
    Ok(rota)
}
