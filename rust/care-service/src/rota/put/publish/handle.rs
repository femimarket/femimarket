use db_service::DbService;

use crate::assigned_to::AssignedTo;
use crate::rota::Rota;
use crate::shifts::{Shift, Status};

pub(crate) async fn publish(
    db_service: &impl DbService,
    id: i64,
    company_id: i64,
) -> Result<Option<Rota>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<Rota>(id).await? {
        Some(rota) => {
            for (shift, staff_id) in db_service
                .filter2::<Shift, i64, Status>("company_id", company_id, "status", Status::Proposed)
                .await?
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
            Ok(Some(rota))
        }
        None => Ok(None),
    }
}
