use crate::db_service::DbService;

use crate::care::list_assigned_to::{CareListAssignedTo, KIND_CARE_LIST_ASSIGNED_TO};
use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};

pub(crate) async fn list_assigned_to(assigned_to_db_service: &impl DbService, shift_db_service: &impl DbService, company_id: u64) -> Result<Vec<CareListAssignedTo>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.company_id == company_id, &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListAssignedTo>; 1000]>::new_uninit().assume_init() };
    let count = assigned_to_db_service
        .filter1000(KIND_CARE_LIST_ASSIGNED_TO, |assigned_to: &CareListAssignedTo| shifts.iter().any(|shift| shift.id == assigned_to.shift_id), &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|assigned_to| unsafe { assigned_to.assume_init_read() }).collect())
}
