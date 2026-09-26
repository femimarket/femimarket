use crate::db_service::DbService;

use crate::history::log::{HistoryLog, KIND_HISTORY_LOG};

pub(crate) async fn log(db_service: &impl DbService) -> Result<Vec<HistoryLog>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<HistoryLog>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_HISTORY_LOG, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count]
        .iter()
        .map(|log| unsafe { log.assume_init_read() })
        .collect())
}
