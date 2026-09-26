use crate::db_service::DbService;

use crate::user::list_meta::{UserListMeta, KIND_USER_LIST_META};

pub(crate) async fn list_meta(db_service: &impl DbService) -> Result<Vec<UserListMeta>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_META, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|meta| unsafe { meta.assume_init_read() }).collect())
}
