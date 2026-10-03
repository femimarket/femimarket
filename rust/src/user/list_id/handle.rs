use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_id::{UserListId, KIND_USER_LIST_ID};
pub(crate) async fn list_id(
    db_service: &impl crate::db_service::DbService,
    wanted: &UserListId,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListId>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            crate::user::list_id::KIND_USER_LIST_ID,
            |user_list_id: &UserListId| user_list_id.passes_filter(wanted, ops),
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_id| unsafe { user_list_id.assume_init_mut() }.list_id());
    Ok(count)
}
pub(crate) async fn post_list_id(
    db_service: &(impl DbService + IdService),
    body: UserListId,
) -> Result<UserListId, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_id = body;
    user_list_id.id = next_id.id();
    user_list_id.kind = u16::from(KIND_USER_LIST_ID);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_id as *const UserListId) as *const u8,
                std::mem::size_of::<UserListId>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_id.post_list_id();
    Ok(user_list_id)
}
pub(crate) async fn put_list_id(
    db_service: &impl DbService,
    body: UserListId,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListId>(body.id).await? {
        Some(_) => {
            let mut user_list_id = body;
            user_list_id.kind = u16::from(KIND_USER_LIST_ID);
            user_list_id.put_list_id();
            db_service
                .update_with_id(
                    user_list_id.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_id as *const UserListId) as *const u8,
                            std::mem::size_of::<UserListId>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_id_user_type(
    db_service: &impl DbService,
    id: u64,
    user_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListId>(id).await? {
        Some(mut user_list_id) => {
            user_list_id.user_type = user_type;
            user_list_id.patch_list_id_user_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_id as *const UserListId) as *const u8,
                            std::mem::size_of::<UserListId>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_id_password(
    db_service: &impl DbService,
    id: u64,
    password: [u8; 32],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListId>(id).await? {
        Some(mut user_list_id) => {
            user_list_id.password = password;
            user_list_id.patch_list_id_password();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_id as *const UserListId) as *const u8,
                            std::mem::size_of::<UserListId>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_id_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListId>(id).await? {
        Some(mut user_list_id) => {
            user_list_id.asset_id = asset_id;
            user_list_id.patch_list_id_asset_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_id as *const UserListId) as *const u8,
                            std::mem::size_of::<UserListId>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
