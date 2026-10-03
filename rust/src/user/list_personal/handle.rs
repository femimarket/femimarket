use crate::user::list_id::UserListId;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_personal::{UserListPersonal, KIND_USER_LIST_PERSONAL};
pub(crate) async fn list_personal(
    db_service: &impl crate::db_service::DbService,
    user_id: u64,
    user_type: u8,
    wanted: &UserListPersonal,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListPersonal>; 1000],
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
            crate::user::list_personal::KIND_USER_LIST_PERSONAL,
            |user_list_personal: &UserListPersonal| {
                user_list_personal.passes_filter(wanted, ops)
                    && (user_type != UserListId::USER_TYPE_STAFF
                        || user_list_personal.user_id == user_id
                        || shared
                            .iter()
                            .any(|shift| shift.staff_id == user_list_personal.user_id)
                        || slots
                            .iter()
                            .any(|slot| slot.user_id == user_list_personal.user_id))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_personal| {
            unsafe { user_list_personal.assume_init_mut() }.list_personal()
        });
    Ok(count)
}
pub(crate) async fn post_list_personal(
    db_service: &(impl DbService + IdService),
    body: UserListPersonal,
) -> Result<UserListPersonal, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_personal = body;
    user_list_personal.id = next_id.id();
    user_list_personal.kind = u16::from(KIND_USER_LIST_PERSONAL);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_personal as *const UserListPersonal) as *const u8,
                std::mem::size_of::<UserListPersonal>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_personal.post_list_personal();
    Ok(user_list_personal)
}
pub(crate) async fn put_list_personal(
    db_service: &impl DbService,
    body: UserListPersonal,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(body.id).await? {
        Some(_) => {
            let mut user_list_personal = body;
            user_list_personal.kind = u16::from(KIND_USER_LIST_PERSONAL);
            user_list_personal.put_list_personal();
            db_service
                .update_with_id(
                    user_list_personal.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_personal_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(id).await? {
        Some(mut user_list_personal) => {
            user_list_personal.user_id = user_id;
            user_list_personal.patch_list_personal_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_personal_date_of_birth(
    db_service: &impl DbService,
    id: u64,
    date_of_birth: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(id).await? {
        Some(mut user_list_personal) => {
            user_list_personal.date_of_birth = date_of_birth;
            user_list_personal.patch_list_personal_date_of_birth();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_personal_gender(
    db_service: &impl DbService,
    id: u64,
    gender: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(id).await? {
        Some(mut user_list_personal) => {
            user_list_personal.gender = gender;
            user_list_personal.patch_list_personal_gender();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_personal_first_name(
    db_service: &impl DbService,
    id: u64,
    first_name: [u8; 12],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(id).await? {
        Some(mut user_list_personal) => {
            user_list_personal.first_name = first_name;
            user_list_personal.patch_list_personal_first_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_personal_last_name(
    db_service: &impl DbService,
    id: u64,
    last_name: [u8; 12],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListPersonal>(id).await? {
        Some(mut user_list_personal) => {
            user_list_personal.last_name = last_name;
            user_list_personal.patch_list_personal_last_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_personal as *const UserListPersonal)
                                as *const u8,
                            std::mem::size_of::<UserListPersonal>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
