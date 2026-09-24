use crate::db_service::DbService;

use crate::care::list_whitelist::{CareListWhitelist, KIND_CARE_LIST_WHITELIST};

pub(crate) async fn list_whitelist(db_service: &impl DbService) -> Result<Vec<CareListWhitelist>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_CARE_LIST_WHITELIST, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut whitelists = found[..count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect::<Vec<_>>();
    whitelists.sort_by_key(|whitelist| whitelist.created_at);
    Ok(whitelists)
}
