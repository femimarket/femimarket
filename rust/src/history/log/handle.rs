use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::history::log::{HistoryLog, KIND_HISTORY_LOG};

pub(crate) async fn log(db_service: &impl DbService, wanted: &HistoryLog, ops: u64) -> Result<Vec<HistoryLog>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<HistoryLog>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_HISTORY_LOG,
            |log: &HistoryLog| {
                log.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count]
        .iter()
        .map(|log| unsafe { log.assume_init_read() })
        .collect())
}

pub(crate) async fn post_log(db_service: &(impl DbService + IdService), body: HistoryLog) -> Result<HistoryLog, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut log = body;
    log.id = next_id.id();
    log.kind = u16::from(KIND_HISTORY_LOG);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(log)
}

pub(crate) async fn put_log(db_service: &impl DbService, body: HistoryLog) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut log = body;
            log.kind = u16::from(KIND_HISTORY_LOG);
            db_service.update_with_id(log.id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_log_target_id(db_service: &impl DbService, id: u64, target_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut log) => {
            log.target_id = target_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_log_root_id(db_service: &impl DbService, id: u64, root_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut log) => {
            log.root_id = root_id;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_log_created_at(db_service: &impl DbService, id: u64, created_at: u32) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut log) => {
            log.created_at = created_at;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_log_target_kind(db_service: &impl DbService, id: u64, target_kind: u16) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut log) => {
            log.target_kind = target_kind;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_log_reason(db_service: &impl DbService, id: u64, reason: [u8; 26]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<HistoryLog>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut log) => {
            log.reason = reason;
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&log as *const HistoryLog) as *const u8, std::mem::size_of::<HistoryLog>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
