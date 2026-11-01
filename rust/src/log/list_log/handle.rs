use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::log::list_log::{KIND_LOG_LIST_LOG, LogListLog};
pub(crate) async fn list_log(
    db_service: &impl DbService,
    wanted: &LogListLog,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<LogListLog>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_LOG_LIST_LOG,
            |log_list_log: &LogListLog| log_list_log.passes_filter(wanted, ops),
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|log_list_log| unsafe { log_list_log.assume_init_mut() }.list_log());
    Ok(count)
}
pub(crate) async fn post_list_log(
    db_service: &(impl DbService + IdService),
    body: LogListLog,
) -> Result<LogListLog, &'static str> {
    let next_id = db_service.next_id().await;
    let mut log_list_log = body;
    log_list_log.id = next_id.id();
    log_list_log.kind = u16::from(KIND_LOG_LIST_LOG);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&log_list_log as *const LogListLog) as *const u8,
                std::mem::size_of::<LogListLog>(),
            )
        })
        .await?;
    next_id.commit();
    Ok(log_list_log)
}
pub(crate) async fn put_list_log(
    db_service: &impl DbService,
    body: LogListLog,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LogListLog>(body.id).await? {
        Some(_) => {
            let mut log_list_log = body;
            log_list_log.kind = u16::from(KIND_LOG_LIST_LOG);
            db_service
                .update_with_id(log_list_log.id, unsafe {
                    std::slice::from_raw_parts(
                        (&log_list_log as *const LogListLog) as *const u8,
                        std::mem::size_of::<LogListLog>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_log_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LogListLog>(id).await? {
        Some(mut log_list_log) => {
            log_list_log.asset_id = asset_id;
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&log_list_log as *const LogListLog) as *const u8,
                        std::mem::size_of::<LogListLog>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_log_password(
    db_service: &impl DbService,
    id: u64,
    password: [u8; 32],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LogListLog>(id).await? {
        Some(mut log_list_log) => {
            log_list_log.password = password;
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&log_list_log as *const LogListLog) as *const u8,
                        std::mem::size_of::<LogListLog>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_log_timestamp(
    db_service: &impl DbService,
    id: u64,
    timestamp: i64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LogListLog>(id).await? {
        Some(mut log_list_log) => {
            log_list_log.timestamp = timestamp;
            db_service
                .update_with_id(id, unsafe {
                    std::slice::from_raw_parts(
                        (&log_list_log as *const LogListLog) as *const u8,
                        std::mem::size_of::<LogListLog>(),
                    )
                })
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
