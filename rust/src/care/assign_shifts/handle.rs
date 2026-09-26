use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::assigned_to::CareAssignedTo;
use crate::care::list_assigned_to::KIND_CARE_LIST_ASSIGNED_TO;
use crate::care::list_rota::CareListRota;
use crate::care::list_shift::CareListShift;

pub(crate) async fn assign_shifts(
    rota_db_service: &impl DbService,
    assigned_to_db_service: &(impl DbService + IdService),
    id: u64,
    shifts: Vec<CareListShift>,
) -> Result<Option<CareListRota>, Box<dyn std::error::Error + Send + Sync>> {
    match rota_db_service.id::<CareListRota>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(rota) => {
            for (shift, staff_id) in shifts
                .iter()
                .flat_map(|shift| [shift.staff1_id(), shift.staff2_id()].into_iter().flatten().map(move |staff_id| (shift, staff_id)))
            {
                let start_time = shift.start_time().ok_or_else(|| format!("shift {} has staff but no start_time", shift.id))?;
                let end_time = shift.end_time().ok_or_else(|| format!("shift {} has staff but no end_time", shift.id))?;
                let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareAssignedTo>; 1000]>::new_uninit().assume_init() };
                let count = assigned_to_db_service
                    .filter1000(
                        KIND_CARE_LIST_ASSIGNED_TO,
                        |assigned_to: &CareAssignedTo| assigned_to.rota_id == id && assigned_to.staff_id == staff_id && assigned_to.shift_id == shift.id,
                        &mut found,
                    )
                    .await
                    .map_err(|error| format!("{error:?}"))?;
                match found[..count].first().map(|assigned_to| unsafe { assigned_to.assume_init_read() }) {
                    Some(stored) => {
                        let assigned_to = CareAssignedTo { start_time, end_time, status: CareAssignedTo::STATUS_FALSE, ..stored };
                        assigned_to_db_service
                            .update_with_id(stored.id, unsafe { std::slice::from_raw_parts((&assigned_to as *const CareAssignedTo) as *const u8, std::mem::size_of::<CareAssignedTo>()) })
                            .await
                            .map_err(|error| format!("{error:?}"))?;
                    }
                    None => {
                        let next_id = assigned_to_db_service.next_id().await;
                        let assigned_to = CareAssignedTo { id: next_id.id(), rota_id: id, staff_id, shift_id: shift.id, start_time, end_time, status: CareAssignedTo::STATUS_FALSE };
                        assigned_to_db_service
                            .create_with_id(unsafe { std::slice::from_raw_parts((&assigned_to as *const CareAssignedTo) as *const u8, std::mem::size_of::<CareAssignedTo>()) })
                            .await
                            .map_err(|error| format!("{error:?}"))?;
                        next_id.commit();
                    }
                }
            }
            Ok(Some(rota))
        }
        None => Ok(None),
    }
}
