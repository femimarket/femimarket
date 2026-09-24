use crate::db_service::DbService;

use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn list_candidate(db_service: &impl DbService, caller: &UserListUser) -> Result<Vec<UserListUser>, Box<dyn std::error::Error + Send + Sync>> {
    let management = caller.user_type == UserListUser::USER_TYPE_MANAGEMENT;
    let mut users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.user_type == UserListUser::USER_TYPE_CANDIDATE && user.company_id() == caller.company_id(), &mut users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(users[..count]
        .iter()
        .map(|user| unsafe { user.assume_init_read() })
        .map(|mut user| {
            user.set_password(None);
            if !management {
                user.set_first_name(None);
                user.set_last_name(None);
                user.set_date_of_birth(None);
                user.set_address_line1(None);
                user.set_address_line2(None);
                user.set_town(None);
                user.set_postcode(None);
                user.set_country(None);
            }
            user
        })
        .collect())
}
