use crate::log::list_log::LogListLog;
use crate::log::read_entry::LogReadEntryDto;
pub(crate) async fn read_entry(
    db_service: &impl crate::db_service::DbService,
    media_dir: &str,
    log_read_entry_dto: LogReadEntryDto,
) -> Result<axum::body::Bytes, &'static str> {
    let mut entries = [0u8; LogReadEntryDto::MAX_COUNT as usize * LogListLog::ENTRY_BYTES];
    if log_read_entry_dto.count == 0 || log_read_entry_dto.count > LogReadEntryDto::MAX_COUNT {
        return Err("count is 0 or more than 16");
    }
    let log = match db_service
        .id::<LogListLog>(log_read_entry_dto.log_id)
        .await?
    {
        Some(log) if log.kind == u16::from(crate::log::list_log::KIND_LOG_LIST_LOG) => log,
        _ => return Err("no log"),
    };
    let mut path_bytes = [0u8; 512];
    let path_length = {
        let mut unwritten = &mut path_bytes[..];
        std::io::Write::write_fmt(
            &mut unwritten,
            format_args!("{media_dir}/{}.txt", log.asset_id),
        )
        .map_err(|_| "the log path is longer than 512 bytes")?;
        512 - unwritten.len()
    };
    let path =
        std::str::from_utf8(&path_bytes[..path_length]).map_err(|_| "the log path is not utf-8")?;
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|_| "the log file could not be opened")?;
    let stored = file
        .metadata()
        .await
        .map_err(|_| "the log file could not be measured")?
        .len()
        / LogListLog::ENTRY_BYTES as u64;
    let end = stored.saturating_sub(log_read_entry_dto.skip);
    let start = end.saturating_sub(log_read_entry_dto.count);
    let length = ((end - start) as usize) * LogListLog::ENTRY_BYTES;
    tokio::io::AsyncSeekExt::seek(
        &mut file,
        std::io::SeekFrom::Start(start * LogListLog::ENTRY_BYTES as u64),
    )
    .await
    .map_err(|_| "the log file could not be read")?;
    tokio::io::AsyncReadExt::read_exact(&mut file, &mut entries[..length])
        .await
        .map_err(|_| "the log file could not be read")?;
    Ok(axum::body::Bytes::copy_from_slice(&entries[..length]))
}
