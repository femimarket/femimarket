use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_holiday::{CareListHoliday, KIND_CARE_LIST_HOLIDAY};
pub(crate) async fn list_holiday(
    db_service: &impl DbService,
    wanted: &CareListHoliday,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListHoliday>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_HOLIDAY,
            |care_list_holiday: &CareListHoliday| {
                care_list_holiday.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_holiday| {
            unsafe { care_list_holiday.assume_init_mut() }.list_holiday()
        });
    Ok(count)
}
pub(crate) async fn post_list_holiday(
    db_service: &(impl DbService + IdService),
    body: CareListHoliday,
) -> Result<CareListHoliday, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_holiday = body;
    care_list_holiday.id = next_id.id();
    care_list_holiday.kind = u16::from(KIND_CARE_LIST_HOLIDAY);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_holiday as *const CareListHoliday) as *const u8,
                std::mem::size_of::<CareListHoliday>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_holiday.post_list_holiday();
    Ok(care_list_holiday)
}
pub(crate) async fn put_list_holiday(
    db_service: &impl DbService,
    body: CareListHoliday,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListHoliday>(body.id).await? {
        Some(_) => {
            let mut care_list_holiday = body;
            care_list_holiday.kind = u16::from(KIND_CARE_LIST_HOLIDAY);
            care_list_holiday.put_list_holiday();
            db_service
                .update_with_id(
                    care_list_holiday.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_holiday as *const CareListHoliday) as *const u8,
                            std::mem::size_of::<CareListHoliday>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_holiday_staff_id(
    db_service: &impl DbService,
    id: u64,
    staff_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListHoliday>(id).await? {
        Some(mut care_list_holiday) => {
            care_list_holiday.staff_id = staff_id;
            care_list_holiday.patch_list_holiday_staff_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_holiday as *const CareListHoliday) as *const u8,
                            std::mem::size_of::<CareListHoliday>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_holiday_availability(
    db_service: &impl DbService,
    id: u64,
    availability: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListHoliday>(id).await? {
        Some(mut care_list_holiday) => {
            care_list_holiday.availability = availability;
            care_list_holiday.patch_list_holiday_availability();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_holiday as *const CareListHoliday) as *const u8,
                            std::mem::size_of::<CareListHoliday>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_holiday_is_on(
    db_service: &impl DbService,
    id: u64,
    is_on: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListHoliday>(id).await? {
        Some(mut care_list_holiday) => {
            care_list_holiday.is_on = is_on;
            care_list_holiday.patch_list_holiday_is_on();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_holiday as *const CareListHoliday) as *const u8,
                            std::mem::size_of::<CareListHoliday>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_holiday_reason(
    db_service: &impl DbService,
    id: u64,
    reason: [u8; 32],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListHoliday>(id).await? {
        Some(mut care_list_holiday) => {
            care_list_holiday.reason = reason;
            care_list_holiday.patch_list_holiday_reason();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_holiday as *const CareListHoliday) as *const u8,
                            std::mem::size_of::<CareListHoliday>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
