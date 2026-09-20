use db_service::DbService;
use id_service::IdService;

use crate::assigned_to::AssignedTo;
use crate::rota::Rota;
use crate::shifts::Shift;

    pub async fn publish(
    db_service: &impl DbService,
    id_service: &mut impl IdService,
    user_id: i64,
    wall_seconds: Option<f64>,
    note: String,
    shifts: &[Shift],
) -> Result<Rota, Box<dyn std::error::Error + Send + Sync>> {
    let rota = db_service
        .create_with_id("rota", Rota {
            id: id_service.next_id("rota").await?,
            wall_seconds,
            note,
            user_id,
            created_at: chrono::Utc::now(),
        })
        .await?;
    id_service.commit_id().await?;
    for (shift, staff_id) in shifts
        .iter()
        .flat_map(|shift| [shift.staff1_id, shift.staff2_id].into_iter().flatten().map(move |staff_id| (shift, staff_id)))
    {
        db_service
            .link("users", staff_id, "assigned_to", "shifts", shift.id, AssignedTo {
                id: id_service.next_id("assigned_to").await?,
                start_time: shift.start_time.ok_or_else(|| format!("shift {} has staff but no start_time", shift.id))?,
                end_time: shift.end_time.ok_or_else(|| format!("shift {} has staff but no end_time", shift.id))?,
            })
            .await?;
        id_service.commit_id().await?;
    }
    tracing::info!(rota = rota.id);
    Ok(rota)
}
