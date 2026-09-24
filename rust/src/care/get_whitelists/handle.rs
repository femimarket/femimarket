use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::care::list_whitelist::{CareListWhitelist, KIND_CARE_LIST_WHITELIST};
use crate::db_service::DbService;

pub(crate) async fn get_whitelists(whitelist_db_service: &impl DbService, shift_db_service: &impl DbService, company_id: u64) -> Result<Vec<CareListWhitelist>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.company_id == company_id, &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
    let count = whitelist_db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |whitelist: &CareListWhitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id),
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect())
}
