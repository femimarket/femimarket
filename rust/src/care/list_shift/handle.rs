use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::db_service::DbService;
use crate::id_service::IdService;
pub(crate) async fn list_shift(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &CareListShift,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListShift>; 1000],
) -> Result<usize, &'static str> {
    let mut found_own: [std::mem::MaybeUninit<CareListShift>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let own_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::care::list_shift::KIND_CARE_LIST_SHIFT,
                    |care_list_shift: &CareListShift| {
                        care_list_shift.passes_filter(wanted, ops)
                            && care_list_shift.staff_id == user_id
                    },
                    &mut found_own,
                )
                .await?
        }
        _ => 0,
    };
    let own = unsafe {
        std::slice::from_raw_parts(found_own.as_ptr() as *const CareListShift, own_count)
    };
    let count = db_service
        .filter1000(
            crate::care::list_shift::KIND_CARE_LIST_SHIFT,
            |care_list_shift: &CareListShift| {
                care_list_shift.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || own.iter().any(|own_shift| {
                            own_shift.rota_id == care_list_shift.rota_id
                                && own_shift.slot_id == care_list_shift.slot_id
                        }))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_shift| unsafe { care_list_shift.assume_init_mut() }.list_shift());
    Ok(count)
}
// pub(crate) async fn get_list_shift(
//     db_service: &impl DbService,
//     id: u64,
// ) -> Result<Option<CareListShift>, &'static str> {
//     match db_service.id::<CareListShift>(id).await? {
//         Some(mut care_list_shift) => {
//             care_list_shift.get_list_shift();
//             Ok(Some(care_list_shift))
//         }
//         None => Ok(None),
//     }
// }
pub(crate) async fn post_list_shift(
    db_service: &(impl DbService + IdService),
    body: CareListShift,
) -> Result<CareListShift, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_shift = body;
    care_list_shift.id = next_id.id();
    care_list_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_shift as *const CareListShift) as *const u8,
                std::mem::size_of::<CareListShift>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_shift.post_list_shift();
    Ok(care_list_shift)
}
pub(crate) async fn put_list_shift(
    db_service: &impl DbService,
    body: CareListShift,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(body.id).await? {
        Some(_) => {
            let mut care_list_shift = body;
            care_list_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
            care_list_shift.put_list_shift();
            db_service
                .update_with_id(care_list_shift.id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_rota_id(
    db_service: &impl DbService,
    id: u64,
    rota_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.rota_id = rota_id;
            care_list_shift.patch_list_shift_rota_id();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_staff_id(
    db_service: &impl DbService,
    id: u64,
    staff_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.staff_id = staff_id;
            care_list_shift.patch_list_shift_staff_id();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_slot_id(
    db_service: &impl DbService,
    id: u64,
    slot_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.slot_id = slot_id;
            care_list_shift.patch_list_shift_slot_id();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_start_time(
    db_service: &impl DbService,
    id: u64,
    start_time: u32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.start_time = start_time;
            care_list_shift.patch_list_shift_start_time();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_end_time(
    db_service: &impl DbService,
    id: u64,
    end_time: u32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.end_time = end_time;
            care_list_shift.patch_list_shift_end_time();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_status(
    db_service: &impl DbService,
    id: u64,
    status: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.status = status;
            care_list_shift.patch_list_shift_status();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_clock_in(
    db_service: &impl DbService,
    id: u64,
    clock_in: u32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.clock_in = clock_in;
            care_list_shift.patch_list_shift_clock_in();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_clock_out(
    db_service: &impl DbService,
    id: u64,
    clock_out: u32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.clock_out = clock_out;
            care_list_shift.patch_list_shift_clock_out();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_shift_rating(
    db_service: &impl DbService,
    id: u64,
    rating: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListShift>(id).await? {
        Some(mut care_list_shift) => {
            care_list_shift.rating = rating;
            care_list_shift.patch_list_shift_rating();
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_shift as *const CareListShift) as *const u8,
                        std::mem::size_of::<CareListShift>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
