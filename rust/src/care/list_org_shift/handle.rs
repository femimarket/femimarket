use crate::db_service::DbService;

use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_org_link::{UserListOrgLink, KIND_USER_LIST_ORG_LINK};

pub(crate) async fn list_org_shift(org_link_db_service: &impl DbService, shift_db_service: &impl DbService, org_id: u64) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_links = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
    let link_count = org_link_db_service
        .filter1000(KIND_USER_LIST_ORG_LINK, |link: &UserListOrgLink| link.org_id == org_id, &mut found_links)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let links = found_links[..link_count].iter().map(|link| unsafe { link.assume_init_read() }).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let count = shift_db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| links.iter().any(|link| link.b_kind == UserListOrgLink::B_KIND_SHIFT && link.b_id == shift.id),
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect())
}
