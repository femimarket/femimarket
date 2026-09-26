use crate::db_service::DbService;

use crate::user::list_personal::{UserListPersonal, KIND_USER_LIST_PERSONAL};

pub(crate) async fn list_personal(db_service: &impl DbService) -> Result<Vec<UserListPersonal>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListPersonal>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_PERSONAL, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|personal| unsafe { personal.assume_init_read() }).collect())
}
