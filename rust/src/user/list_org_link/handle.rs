use crate::db_service::DbService;

use crate::user::list_org_link::{UserListOrgLink, KIND_USER_LIST_ORG_LINK};

pub(crate) async fn list_org_link(db_service: &impl DbService) -> Result<Vec<UserListOrgLink>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_ORG_LINK, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|link| unsafe { link.assume_init_read() }).collect())
}
