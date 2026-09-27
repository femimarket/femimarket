use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_holiday::{CareListHoliday, KIND_CARE_LIST_HOLIDAY};

pub(crate) async fn list_holiday(db_service: &impl DbService, wanted: &CareListHoliday, ops: u64) -> Result<Vec<CareListHoliday>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_HOLIDAY,
            |holiday: &CareListHoliday| {
                holiday.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|holiday| unsafe { holiday.assume_init_mut() }.list_holiday());
    let mut holidays = found[..count].iter().map(|holiday| unsafe { holiday.assume_init_read() }).collect::<Vec<_>>();
    holidays.sort_by_key(|holiday| holiday.id);
    Ok(holidays)
}

pub(crate) async fn post_list_holiday(db_service: &(impl DbService + IdService), body: CareListHoliday) -> Result<CareListHoliday, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut holiday = body;
    holiday.id = next_id.id();
    holiday.kind = u16::from(KIND_CARE_LIST_HOLIDAY);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    holiday.post_list_holiday();
    Ok(holiday)
}

pub(crate) async fn put_list_holiday(db_service: &impl DbService, body: CareListHoliday) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListHoliday>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut holiday = body;
            holiday.kind = u16::from(KIND_CARE_LIST_HOLIDAY);
            holiday.put_list_holiday();
            db_service.update_with_id(holiday.id, unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_holiday_staff_id(db_service: &impl DbService, id: u64, staff_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListHoliday>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut holiday) => {
            holiday.staff_id = staff_id;
            holiday.patch_list_holiday_staff_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_holiday_availability(db_service: &impl DbService, id: u64, availability: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListHoliday>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut holiday) => {
            holiday.availability = availability;
            holiday.patch_list_holiday_availability();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_holiday_is_on(db_service: &impl DbService, id: u64, is_on: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListHoliday>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut holiday) => {
            holiday.is_on = is_on;
            holiday.patch_list_holiday_is_on();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_holiday_reason(db_service: &impl DbService, id: u64, reason: [u8; 32]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListHoliday>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut holiday) => {
            holiday.reason = reason;
            holiday.patch_list_holiday_reason();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&holiday as *const CareListHoliday) as *const u8, std::mem::size_of::<CareListHoliday>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
