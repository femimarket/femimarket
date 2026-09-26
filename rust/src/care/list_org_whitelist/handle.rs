use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::care::list_whitelist::{CareListWhitelist, KIND_CARE_LIST_WHITELIST};
use crate::db_service::DbService;
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn list_org_whitelist(
    whitelist_db_service: &impl DbService,
    user_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    org_id: u64,
) -> Result<Vec<CareListWhitelist>, Box<dyn std::error::Error + Send + Sync>> {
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
    let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
    let count = whitelist_db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |whitelist: &CareListWhitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id),
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect())
}
