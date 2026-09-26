use crate::db_service::DbService;

use crate::care::list_assigned_to::{CareListAssignedTo, KIND_CARE_LIST_ASSIGNED_TO};
use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn get_org_assign_shifts(
    assigned_to_db_service: &impl DbService,
    user_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    org_id: u64,
) -> Result<Vec<CareListAssignedTo>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id() == Some(org_id), &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let user_ids = found_users[..user_count].iter().map(|user| unsafe { user.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| user_ids.contains(&shift.user_id), &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shift_ids = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListAssignedTo>; 1000]>::new_uninit().assume_init() };
    let count = assigned_to_db_service
        .filter1000(KIND_CARE_LIST_ASSIGNED_TO, |assigned_to: &CareListAssignedTo| shift_ids.contains(&assigned_to.shift_id), &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|assigned_to| unsafe { assigned_to.assume_init_read() }).collect())
}
