use crate::db_service::DbService;

use crate::user::list_org::{UserListOrg, KIND_USER_LIST_ORG};

pub(crate) async fn list_org(db_service: &impl DbService) -> Result<Vec<UserListOrg>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListOrg>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_ORG, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|org| unsafe { org.assume_init_read() }).collect())
}
