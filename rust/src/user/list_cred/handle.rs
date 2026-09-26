use crate::db_service::DbService;

use crate::user::list_cred::{UserListCred, KIND_USER_LIST_CRED};

pub(crate) async fn list_cred(db_service: &impl DbService) -> Result<Vec<UserListCred>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListCred>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_CRED, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count]
        .iter()
        .map(|cred| {
            let mut cred = unsafe { cred.assume_init_read() };
            cred.password = [0; 32];
            cred
        })
        .collect())
}
