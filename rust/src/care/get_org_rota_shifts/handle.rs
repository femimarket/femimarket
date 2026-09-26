use crate::db_service::DbService;

use crate::care::list_rota_shift::{CareListRotaShift, KIND_CARE_LIST_ROTA_SHIFT};
use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_org_link::{UserListOrgLink, KIND_USER_LIST_ORG_LINK};

pub(crate) async fn get_org_rota_shifts(
    rota_shift_db_service: &impl DbService,
    org_link_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    org_id: u64,
) -> Result<Vec<CareListRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_links = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
    let link_count = org_link_db_service
        .filter1000(KIND_USER_LIST_ORG_LINK, |link: &UserListOrgLink| link.org_id == org_id, &mut found_links)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let links = found_links[..link_count].iter().map(|link| unsafe { link.assume_init_read() }).collect::<Vec<_>>();
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| links.iter().any(|link| link.b_kind == UserListOrgLink::B_KIND_SHIFT && link.b_id == shift.id),
            &mut found_shifts,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shift_ids = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListRotaShift>; 1000]>::new_uninit().assume_init() };
    let count = rota_shift_db_service
        .filter1000(KIND_CARE_LIST_ROTA_SHIFT, |rota_shift: &CareListRotaShift| shift_ids.contains(&rota_shift.shift_id), &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect())
}
