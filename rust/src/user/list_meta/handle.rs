use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_meta::{UserListMeta, KIND_USER_LIST_META};
pub(crate) async fn list_meta(
    db_service: &impl DbService,
    wanted: &UserListMeta,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListMeta>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_USER_LIST_META,
            |meta: &UserListMeta| { meta.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|meta| unsafe { meta.assume_init_mut() }.list_meta());
    Ok(count)
}
pub(crate) async fn post_list_meta(
    db_service: &(impl DbService + IdService),
    body: UserListMeta,
) -> Result<UserListMeta, &'static str> {
    let next_id = db_service.next_id().await;
    let mut meta = body;
    meta.id = next_id.id();
    meta.kind = u16::from(KIND_USER_LIST_META);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&meta as *const UserListMeta) as *const u8,
                std::mem::size_of::<UserListMeta>(),
            )
        })
        .await?;
    next_id.commit();
    meta.post_list_meta();
    Ok(meta)
}
pub(crate) async fn put_list_meta(
    db_service: &impl DbService,
    body: UserListMeta,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(body.id).await? {
        Some(_) => {
            let mut meta = body;
            meta.kind = u16::from(KIND_USER_LIST_META);
            meta.put_list_meta();
            db_service
                .update_with_id(
                    meta.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.user_id = user_id;
            meta.patch_list_meta_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_availability(
    db_service: &impl DbService,
    id: u64,
    availability: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.availability = availability;
            meta.patch_list_meta_availability();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_break_mins(
    db_service: &impl DbService,
    id: u64,
    break_mins: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.break_mins = break_mins;
            meta.patch_list_meta_break_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_break_required_after_mins(
    db_service: &impl DbService,
    id: u64,
    break_required_after_mins: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.break_required_after_mins = break_required_after_mins;
            meta.patch_list_meta_break_required_after_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_transport(
    db_service: &impl DbService,
    id: u64,
    transport: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.transport = transport;
            meta.patch_list_meta_transport();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_distinct_staff_per_day(
    db_service: &impl DbService,
    id: u64,
    distinct_staff_per_day: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.distinct_staff_per_day = distinct_staff_per_day;
            meta.patch_list_meta_distinct_staff_per_day();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_staff_call_per_day(
    db_service: &impl DbService,
    id: u64,
    staff_call_per_day: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.staff_call_per_day = staff_call_per_day;
            meta.patch_list_meta_staff_call_per_day();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_meta_username(
    db_service: &impl DbService,
    id: u64,
    username: [u8; 12],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(id).await? {
        Some(mut meta) => {
            meta.username = username;
            meta.patch_list_meta_username();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&meta as *const UserListMeta) as *const u8,
                            std::mem::size_of::<UserListMeta>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
