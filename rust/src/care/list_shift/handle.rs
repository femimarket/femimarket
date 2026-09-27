use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};

pub(crate) async fn list_shift(db_service: &impl DbService, wanted: &CareListShift, ops: u64) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| {
                shift.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|shift| unsafe { shift.assume_init_mut() }.list_shift());
    Ok(found[..count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect())
}

pub(crate) async fn get_list_shift(db_service: &impl DbService, id: u64) -> Result<Option<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.get_list_shift();
            Ok(Some(shift))
        }
        None => Ok(None),
    }
}

pub(crate) async fn post_list_shift(db_service: &(impl DbService + IdService), body: CareListShift) -> Result<CareListShift, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut shift = body;
    shift.id = next_id.id();
    shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    shift.post_list_shift();
    Ok(shift)
}

pub(crate) async fn put_list_shift(db_service: &impl DbService, body: CareListShift) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut shift = body;
            shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
            shift.put_list_shift();
            db_service.update_with_id(shift.id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_rota_id(db_service: &impl DbService, id: u64, rota_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.rota_id = rota_id;
            shift.patch_list_shift_rota_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_staff_id(db_service: &impl DbService, id: u64, staff_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.staff_id = staff_id;
            shift.patch_list_shift_staff_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_slot_id(db_service: &impl DbService, id: u64, slot_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.slot_id = slot_id;
            shift.patch_list_shift_slot_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_start_time(db_service: &impl DbService, id: u64, start_time: u32) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.start_time = start_time;
            shift.patch_list_shift_start_time();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_end_time(db_service: &impl DbService, id: u64, end_time: u32) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.end_time = end_time;
            shift.patch_list_shift_end_time();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_shift_status(db_service: &impl DbService, id: u64, status: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListShift>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut shift) => {
            shift.status = status;
            shift.patch_list_shift_status();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
