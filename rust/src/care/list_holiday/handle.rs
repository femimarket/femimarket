use crate::db_service::DbService;

use crate::care::list_holiday::{CareListHoliday, KIND_CARE_LIST_HOLIDAY};

pub(crate) async fn list_holiday(db_service: &impl DbService) -> Result<Vec<CareListHoliday>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_CARE_LIST_HOLIDAY, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut holidays = found[..count].iter().map(|holiday| unsafe { holiday.assume_init_read() }).collect::<Vec<_>>();
    holidays.sort_by_key(|holiday| holiday.created_at);
    Ok(holidays)
}
