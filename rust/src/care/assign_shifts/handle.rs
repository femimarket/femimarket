use crate::db_service::DbService;

use crate::care::assigned_to::AssignedTo;
use crate::care::rota::Rota;
use crate::care::shifts::Shift;
use crate::edges::Edge;

pub(crate) async fn assign_shifts(
    db_service: &impl DbService,
    id: i64,
    shifts: Vec<Shift>,
) -> Result<Option<Rota>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Rota>(id).await? {
        Some(rota) => {
            for (shift, staff_id) in shifts
                .iter()
                .flat_map(|shift| [shift.staff1_id, shift.staff2_id].into_iter().flatten().map(move |staff_id| (shift, staff_id)))
            {
                db_service
                    .link_once(staff_id, "assigned_to", shift.id, AssignedTo {
                        id: 0,
                        start_time: shift.start_time.ok_or_else(|| format!("shift {} has staff but no start_time", shift.id))?,
                        end_time: shift.end_time.ok_or_else(|| format!("shift {} has staff but no end_time", shift.id))?,
                        status: false,
                    })
                    .await?;
            }
            Ok(Some(rota))
        }
        None => Ok(None),
    }
}
