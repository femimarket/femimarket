use crate::care::list_shift::CareListShift;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_slot::{CareListSlot, KIND_CARE_LIST_SLOT};
pub(crate) async fn list_slot(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &CareListSlot,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListSlot>; 1000],
) -> Result<usize, &'static str> {
    let mut found_own: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let own_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::care::list_shift::KIND_CARE_LIST_SHIFT,
                    |care_list_shift: &CareListShift| {
                        care_list_shift.staff_id == user_id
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
            crate::care::list_slot::KIND_CARE_LIST_SLOT,
            |care_list_slot: &CareListSlot| {
                care_list_slot.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || own
                            .iter()
                            .any(|own_shift| own_shift.slot_id == care_list_slot.id))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_slot| {
            unsafe { care_list_slot.assume_init_mut() }.list_slot()
        });
    Ok(count)
}
pub(crate) async fn get_list_slot(
    db_service: &impl DbService,
    id: u64,
) -> Result<Option<CareListSlot>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.get_list_slot();
            Ok(Some(care_list_slot))
        }
        None => Ok(None),
    }
}
pub(crate) async fn post_list_slot(
    db_service: &(impl DbService + IdService),
    body: CareListSlot,
) -> Result<CareListSlot, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_slot = body;
    care_list_slot.id = next_id.id();
    care_list_slot.kind = u16::from(KIND_CARE_LIST_SLOT);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_slot as *const CareListSlot) as *const u8,
                std::mem::size_of::<CareListSlot>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_slot.post_list_slot();
    Ok(care_list_slot)
}
pub(crate) async fn put_list_slot(
    db_service: &impl DbService,
    body: CareListSlot,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(body.id).await? {
        Some(_) => {
            let mut care_list_slot = body;
            care_list_slot.kind = u16::from(KIND_CARE_LIST_SLOT);
            care_list_slot.put_list_slot();
            db_service
                .update_with_id(
                    care_list_slot.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.user_id = user_id;
            care_list_slot.patch_list_slot_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_start_time(
    db_service: &impl DbService,
    id: u64,
    start_time: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.start_time = start_time;
            care_list_slot.patch_list_slot_start_time();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_end_time(
    db_service: &impl DbService,
    id: u64,
    end_time: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.end_time = end_time;
            care_list_slot.patch_list_slot_end_time();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_duration_mins(
    db_service: &impl DbService,
    id: u64,
    duration_mins: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.duration_mins = duration_mins;
            care_list_slot.patch_list_slot_duration_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_earliest_start(
    db_service: &impl DbService,
    id: u64,
    earliest_start: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.earliest_start = earliest_start;
            care_list_slot.patch_list_slot_earliest_start();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_latest_start(
    db_service: &impl DbService,
    id: u64,
    latest_start: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.latest_start = latest_start;
            care_list_slot.patch_list_slot_latest_start();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_ideal_start(
    db_service: &impl DbService,
    id: u64,
    ideal_start: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.ideal_start = ideal_start;
            care_list_slot.patch_list_slot_ideal_start();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_permissioned_from(
    db_service: &impl DbService,
    id: u64,
    permissioned_from: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.permissioned_from = permissioned_from;
            care_list_slot.patch_list_slot_permissioned_from();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_permissioned_to(
    db_service: &impl DbService,
    id: u64,
    permissioned_to: u16,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.permissioned_to = permissioned_to;
            care_list_slot.patch_list_slot_permissioned_to();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_weight(
    db_service: &impl DbService,
    id: u64,
    weight: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.weight = weight;
            care_list_slot.patch_list_slot_weight();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_max_late_mins(
    db_service: &impl DbService,
    id: u64,
    max_late_mins: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.max_late_mins = max_late_mins;
            care_list_slot.patch_list_slot_max_late_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_max_early_leave_min(
    db_service: &impl DbService,
    id: u64,
    max_early_leave_min: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.max_early_leave_min = max_early_leave_min;
            care_list_slot.patch_list_slot_max_early_leave_min();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_staffs_early_leave_count(
    db_service: &impl DbService,
    id: u64,
    staffs_early_leave_count: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.staffs_early_leave_count = staffs_early_leave_count;
            care_list_slot.patch_list_slot_staffs_early_leave_count();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_staffs_required(
    db_service: &impl DbService,
    id: u64,
    staffs_required: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.staffs_required = staffs_required;
            care_list_slot.patch_list_slot_staffs_required();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_availability(
    db_service: &impl DbService,
    id: u64,
    availability: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.availability = availability;
            care_list_slot.patch_list_slot_availability();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_slot_type(
    db_service: &impl DbService,
    id: u64,
    slot_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.slot_type = slot_type;
            care_list_slot.patch_list_slot_slot_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_slot_gender(
    db_service: &impl DbService,
    id: u64,
    gender: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListSlot>(id).await? {
        Some(mut care_list_slot) => {
            care_list_slot.gender = gender;
            care_list_slot.patch_list_slot_gender();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_slot as *const CareListSlot) as *const u8,
                            std::mem::size_of::<CareListSlot>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
