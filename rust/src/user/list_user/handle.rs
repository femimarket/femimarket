use crate::db_service::DbService;

use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn list_user(db_service: &impl DbService) -> Result<Vec<UserListUser>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_USER_LIST_USER, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count]
        .iter()
        .map(|user| unsafe { user.assume_init_read() })
        .map(|mut user| {
            user.set_password(None);
            user
        })
        .collect())
}
