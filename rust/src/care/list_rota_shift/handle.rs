use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_rota_shift::{CareListRotaShift, KIND_CARE_LIST_ROTA_SHIFT};
use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn list_rota_shift(
    rota_shift_db_service: &impl DbService,
    user_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    company_id: u64,
    wanted: &CareListRotaShift,
    ops: u64,
) -> Result<Vec<CareListRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id == company_id, &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let user_ids = found_users[..user_count].iter().map(|user| unsafe { user.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| user_ids.contains(&shift.user_id), &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shift_ids = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListRotaShift>; 1000]>::new_uninit().assume_init() };
    let count = rota_shift_db_service
        .filter1000(
            KIND_CARE_LIST_ROTA_SHIFT,
            |rota_shift: &CareListRotaShift| {
                shift_ids.contains(&rota_shift.shift_id)
                    && rota_shift.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect())
}

pub(crate) async fn get_list_rota_shift(db_service: &impl DbService, id: u64) -> Result<Option<CareListRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))?)
}

pub(crate) async fn post_list_rota_shift(db_service: &(impl DbService + IdService), body: CareListRotaShift) -> Result<CareListRotaShift, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut rota_shift = body;
    rota_shift.id = next_id.id();
    rota_shift.kind = u16::from(KIND_CARE_LIST_ROTA_SHIFT);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(rota_shift)
}

pub(crate) async fn put_list_rota_shift(db_service: &impl DbService, body: CareListRotaShift) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut rota_shift = body;
            rota_shift.kind = u16::from(KIND_CARE_LIST_ROTA_SHIFT);
            db_service.update_with_id(rota_shift.id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_rota_id(db_service: &impl DbService, id: u64, rota_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.rota_id = rota_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_staff_id(db_service: &impl DbService, id: u64, staff_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.staff_id = staff_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_shift_id(db_service: &impl DbService, id: u64, shift_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.shift_id = shift_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_start_time(db_service: &impl DbService, id: u64, start_time: u32) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.start_time = start_time;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_end_time(db_service: &impl DbService, id: u64, end_time: u32) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.end_time = end_time;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_shift_status(db_service: &impl DbService, id: u64, status: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRotaShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota_shift) => {
            rota_shift.status = status;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota_shift as *const CareListRotaShift) as *const u8, std::mem::size_of::<CareListRotaShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
