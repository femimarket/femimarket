use crate::db_service::DbService;

use crate::care::list_weight::{CareListWeight, KIND_CARE_LIST_WEIGHT};

pub(crate) async fn list_weight(db_service: &impl DbService) -> Result<Vec<CareListWeight>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_CARE_LIST_WEIGHT, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut weights = found[..count].iter().map(|weight| unsafe { weight.assume_init_read() }).collect::<Vec<_>>();
    weights.sort_by_key(|weight| weight.created_at);
    Ok(weights)
}
