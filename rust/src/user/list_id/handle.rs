use crate::db_service::DbService;

use crate::user::list_id::{UserListId, KIND_USER_LIST_ID};

pub(crate) async fn list_id(db_service: &impl DbService) -> Result<Vec<UserListId>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListId>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_ID, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|id| unsafe { id.assume_init_read() }).collect())
}
