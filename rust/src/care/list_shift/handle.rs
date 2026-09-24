use crate::db_service::DbService;

use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};

pub(crate) async fn list_shift(db_service: &impl DbService, company_id: u64) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.company_id == company_id, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect())
}
