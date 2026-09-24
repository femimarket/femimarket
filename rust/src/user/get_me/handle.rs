use crate::db_service::DbService;

use crate::user::list_user::UserListUser as User;
use crate::user::list_user::KIND_USER_LIST_USER;

pub(crate) async fn get_me(db_service: &impl DbService, password: &str) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    let mut password_bytes = [0u8; 32];
    password_bytes
        .get_mut(..password.len())
        .ok_or("password is longer than 32 bytes")?
        .copy_from_slice(password.as_bytes());
    let mut users = unsafe { Box::<[std::mem::MaybeUninit<User>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_USER_LIST_USER, |user: &User| user.password() == Some(password_bytes), &mut users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(users[..count].first().map(|user| unsafe { user.assume_init_read() }))
}
