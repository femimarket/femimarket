use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn list_shift(user_db_service: &impl DbService, shift_db_service: &impl DbService, company_id: u64, wanted: &CareListShift, ops: u64) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id == company_id, &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let user_ids = found_users[..user_count].iter().map(|user| unsafe { user.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let count = shift_db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| {
                user_ids.contains(&shift.user_id)
                    && shift.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect())
}

pub(crate) async fn get_list_shift(db_service: &impl DbService, id: u64) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))?)
}

pub(crate) async fn post_list_shift(db_service: &(impl DbService + IdService), body: CareListShift) -> Result<CareListShift, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut shift = body;
    shift.id = next_id.id();
    shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(shift)
}

pub(crate) async fn put_list_shift(db_service: &impl DbService, body: CareListShift) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut shift = body;
            shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
            db_service.update_with_id(shift.id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.user_id = user_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_start_time(db_service: &impl DbService, id: u64, start_time: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.start_time = start_time;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_end_time(db_service: &impl DbService, id: u64, end_time: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.end_time = end_time;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_duration_mins(db_service: &impl DbService, id: u64, duration_mins: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.duration_mins = duration_mins;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_earliest_start(db_service: &impl DbService, id: u64, earliest_start: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.earliest_start = earliest_start;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_latest_start(db_service: &impl DbService, id: u64, latest_start: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.latest_start = latest_start;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_ideal_start(db_service: &impl DbService, id: u64, ideal_start: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.ideal_start = ideal_start;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_permissioned_from(db_service: &impl DbService, id: u64, permissioned_from: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.permissioned_from = permissioned_from;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_permissioned_to(db_service: &impl DbService, id: u64, permissioned_to: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.permissioned_to = permissioned_to;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_weight(db_service: &impl DbService, id: u64, weight: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.weight = weight;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_max_late_mins(db_service: &impl DbService, id: u64, max_late_mins: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.max_late_mins = max_late_mins;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_max_early_leave_min(db_service: &impl DbService, id: u64, max_early_leave_min: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.max_early_leave_min = max_early_leave_min;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_staffs_early_leave_count(db_service: &impl DbService, id: u64, staffs_early_leave_count: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.staffs_early_leave_count = staffs_early_leave_count;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_staffs_required(db_service: &impl DbService, id: u64, staffs_required: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.staffs_required = staffs_required;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_availability(db_service: &impl DbService, id: u64, availability: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.availability = availability;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_shift_type(db_service: &impl DbService, id: u64, shift_type: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.shift_type = shift_type;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_gender(db_service: &impl DbService, id: u64, gender: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.gender = gender;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
