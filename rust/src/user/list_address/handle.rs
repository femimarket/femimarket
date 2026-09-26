use crate::db_service::DbService;

use crate::user::list_address::{UserListAddress, KIND_USER_LIST_ADDRESS};

pub(crate) async fn list_address(db_service: &impl DbService) -> Result<Vec<UserListAddress>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_ADDRESS, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|address| unsafe { address.assume_init_read() }).collect())
}
