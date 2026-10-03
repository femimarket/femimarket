use crate::user::list_id::UserListId;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_meta::{UserListMeta, KIND_USER_LIST_META};
pub(crate) async fn list_meta(
    db_service: &impl crate::db_service::DbService,
    user_id: u64,
    user_type: u8,
    wanted: &UserListMeta,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListMeta>; 1000],
) -> Result<usize, &'static str> {
    let mut found_own: [std::mem::MaybeUninit<
        crate::care::list_shift::CareListShift,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let own_count = match user_type {
        UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::care::list_shift::KIND_CARE_LIST_SHIFT,
                    |care_list_shift: &crate::care::list_shift::CareListShift| {
                        care_list_shift.staff_id == user_id
                    },
                    &mut found_own,
                )
                .await?
        }
        _ => 0,
    };
    let own = unsafe {
        std::slice::from_raw_parts(
            found_own.as_ptr() as *const crate::care::list_shift::CareListShift,
            own_count,
        )
    };
    let mut found_shared: [std::mem::MaybeUninit<
        crate::care::list_shift::CareListShift,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let shared_count = match user_type {
        UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::care::list_shift::KIND_CARE_LIST_SHIFT,
                    |care_list_shift: &crate::care::list_shift::CareListShift| {
                        own
                            .iter()
                            .any(|own_shift| {
                                own_shift.rota_id == care_list_shift.rota_id
                                    && own_shift.slot_id == care_list_shift.slot_id
                            })
                    },
                    &mut found_shared,
                )
                .await?
        }
        _ => 0,
    };
    let shared = unsafe {
        std::slice::from_raw_parts(
            found_shared.as_ptr() as *const crate::care::list_shift::CareListShift,
            shared_count,
        )
    };
    let mut found_slots: [std::mem::MaybeUninit<
        crate::care::list_slot::CareListSlot,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let slot_count = match user_type {
        UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::care::list_slot::KIND_CARE_LIST_SLOT,
                    |care_list_slot: &crate::care::list_slot::CareListSlot| {
                        own
                            .iter()
                            .any(|own_shift| own_shift.slot_id == care_list_slot.id)
                    },
                    &mut found_slots,
                )
                .await?
        }
        _ => 0,
    };
    let slots = unsafe {
        std::slice::from_raw_parts(
            found_slots.as_ptr() as *const crate::care::list_slot::CareListSlot,
            slot_count,
        )
    };
    let count = db_service
        .filter1000(
            crate::user::list_meta::KIND_USER_LIST_META,
            |user_list_meta: &UserListMeta| {
                user_list_meta.passes_filter(wanted, ops)
                    && (user_type != UserListId::USER_TYPE_STAFF
                        || user_list_meta.user_id == user_id
                        || shared
                            .iter()
                            .any(|shift| shift.staff_id == user_list_meta.user_id)
                        || slots
                            .iter()
                            .any(|slot| slot.user_id == user_list_meta.user_id))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_meta| {
            unsafe { user_list_meta.assume_init_mut() }.list_meta()
        });
    Ok(count)
}
pub(crate) async fn post_list_meta(
    db_service: &(impl DbService + IdService),
    body: UserListMeta,
) -> Result<UserListMeta, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_meta = body;
    user_list_meta.id = next_id.id();
    user_list_meta.kind = u16::from(KIND_USER_LIST_META);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_meta as *const UserListMeta) as *const u8,
                std::mem::size_of::<UserListMeta>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_meta.post_list_meta();
    Ok(user_list_meta)
}
pub(crate) async fn put_list_meta(
    db_service: &impl DbService,
    body: UserListMeta,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListMeta>(body.id).await? {
        Some(_) => {
            let mut user_list_meta = body;
            user_list_meta.kind = u16::from(KIND_USER_LIST_META);
            user_list_meta.put_list_meta();
            db_service
                .update_with_id(
                    user_list_meta.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.user_id = user_id;
            user_list_meta.patch_list_meta_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.availability = availability;
            user_list_meta.patch_list_meta_availability();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.break_mins = break_mins;
            user_list_meta.patch_list_meta_break_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.break_required_after_mins = break_required_after_mins;
            user_list_meta.patch_list_meta_break_required_after_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.transport = transport;
            user_list_meta.patch_list_meta_transport();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.distinct_staff_per_day = distinct_staff_per_day;
            user_list_meta.patch_list_meta_distinct_staff_per_day();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.staff_call_per_day = staff_call_per_day;
            user_list_meta.patch_list_meta_staff_call_per_day();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
        Some(mut user_list_meta) => {
            user_list_meta.username = username;
            user_list_meta.patch_list_meta_username();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_meta as *const UserListMeta) as *const u8,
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
