use super::*;
pub async fn log_requests(
    axum::extract::State(log_state): axum::extract::State<AppState>,
    axum::extract::State(media_log_state): axum::extract::State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    request.extensions_mut().insert(media_log_state);
    let method = request.method().clone();
    let uri = request.uri().clone();
    let ip = match request
        .extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
    {
        Some(axum::extract::ConnectInfo(address)) => address.ip().to_string(),
        None => "?".to_string(),
    };
    let host = match request
        .headers()
        .get("x-forwarded-host")
        .or_else(|| request.headers().get(axum::http::header::HOST))
        .map(|value| value.to_str())
    {
        Some(Ok(forwarded)) => match forwarded.split(':').next() {
            Some(first) => first.trim().to_string(),
            None => "?".to_string(),
        },
        _ => "?".to_string(),
    };
    let start = Instant::now();
    let ((response, (user_id, password, name_bytes, name_length)), span) = SPAN
        .scope(
            std::cell::Cell::new(unsafe { std::mem::zeroed::<SpanFields>() }),
            async {
                let called = CALLER
                    .scope(
                        std::cell::Cell::new((
                            u64::MAX,
                            [0u8; 32],
                            [0u8; crate::user::list_id::UserListId::DISPLAY_NAME_BYTES],
                            0,
                        )),
                        async {
                            let response = next.run(request).await;
                            (response, CALLER.with(|caller| caller.get()))
                        },
                    )
                    .await;
                (called, SPAN.with(|fields| fields.get()))
            },
        )
        .await;
    let duration_ms = start.elapsed().as_millis();
    let status = response.status();
    let user = match user_id {
        u64::MAX => None,
        id => Some(id),
    };
    let name = match std::str::from_utf8(&name_bytes[..name_length]) {
        Ok("") => None,
        Ok(text) => Some(text),
        Err(_) => Some("?"),
    };
    if user_id != u64::MAX {
        use crate::asset::list_file::AssetListFile;
        use crate::db_service::DbService;
        use crate::id_service::IdService;
        use crate::log::list_log::LogListLog;
        let mut segments = uri.path().split('/').filter(|segment| !segment.is_empty());
        let namespace = match segments.next() {
            Some("api") => match segments.next() {
                Some(namespace) => namespace,
                None => "",
            },
            Some(first) => first,
            None => "",
        };
        let now = chrono::Utc::now().timestamp_millis();
        let mut time = [0u8; 20];
        let mut user_digits = [0u8; 20];
        let mut status_digits = [0u8; 3];
        let mut duration_digits = [0u8; 20];
        let mut lengths = [0usize; 4];
        for (index, (buffer, value)) in [
            (&mut time[..], now as u128),
            (&mut user_digits[..], u128::from(user_id)),
            (&mut status_digits[..], u128::from(status.as_u16())),
            (&mut duration_digits[..], duration_ms),
        ]
        .into_iter()
        .enumerate()
        {
            let capacity = buffer.len();
            let mut unwritten = buffer;
            match std::io::Write::write_fmt(&mut unwritten, format_args!("{value}")) {
                Ok(()) => lengths[index] = capacity - unwritten.len(),
                Err(_) => lengths[index] = 0,
            }
        }
        let status_level = match status.as_u16() {
            500.. => 3,
            400.. => 2,
            _ => 1,
        };
        let level: &[u8] = match span.event_level.max(status_level) {
            3 => b"ERROR",
            2 => b"WARN",
            _ => b"INFO",
        };
        let mut entry = [b' '; LogListLog::ENTRY_BYTES];
        entry[LogListLog::ENTRY_BYTES - 1] = b'\n';
        let mut at = 0;
        for (field, width) in [
            &time[..lengths[0]],
            namespace.as_bytes(),
            &user_digits[..lengths[1]],
            &name_bytes[..name_length],
            method.as_str().as_bytes(),
            &status_digits[..lengths[2]],
            &duration_digits[..lengths[3]],
            ip.as_bytes(),
            uri.path().as_bytes(),
            &span.name[..span.name_length],
            &span.message[..span.message_length],
            &span.file[..span.file_length],
            &span.prompt[..span.prompt_length],
            &span.reply[..span.reply_length],
            level,
            &span.event[..span.event_length],
            &span.static_message[..span.static_message_length],
        ]
        .into_iter()
        .zip(LogListLog::ENTRY_WIDTHS)
        {
            let kept = field.len().min(width);
            entry[at..at + kept].copy_from_slice(&field[..kept]);
            at += width + 1;
        }
        for byte in entry[..LogListLog::ENTRY_BYTES - 1].iter_mut() {
            if *byte == b'\n' || *byte == b'\r' {
                *byte = b' ';
            }
        }
        let writer = LOG_WRITER.lock().await;
        let saved: Result<(), &'static str> = async {
            let mut found: [std::mem::MaybeUninit<LogListLog>; 1000] =
                unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = log_state
                .database
                .filter1000(
                    crate::log::list_log::KIND_LOG_LIST_LOG,
                    |log: &LogListLog| log.password == password,
                    &mut found,
                )
                .await?;
            let asset_id = match count {
                0 => {
                    let mut file: AssetListFile = unsafe { std::mem::zeroed() };
                    file.kind = u16::from(crate::asset::list_file::KIND_ASSET_LIST_FILE);
                    file.asset_type = AssetListFile::ASSET_TYPE_TEXT;
                    file.mime = AssetListFile::MIME_TEXT_PLAIN;
                    let next_id = log_state.database.next_id().await;
                    file.id = next_id.id();
                    log_state
                        .database
                        .create_with_id(unsafe {
                            std::slice::from_raw_parts(
                                (&file as *const AssetListFile) as *const u8,
                                64,
                            )
                        })
                        .await?;
                    next_id.commit();
                    let mut log: LogListLog = unsafe { std::mem::zeroed() };
                    log.kind = u16::from(crate::log::list_log::KIND_LOG_LIST_LOG);
                    log.asset_id = file.id;
                    log.password = password;
                    log.timestamp = now;
                    let next_id = log_state.database.next_id().await;
                    log.id = next_id.id();
                    log_state
                        .database
                        .create_with_id(unsafe {
                            std::slice::from_raw_parts((&log as *const LogListLog) as *const u8, 64)
                        })
                        .await?;
                    next_id.commit();
                    file.id
                }
                _ => {
                    let mut log = unsafe { found[0].assume_init() };
                    log.timestamp = now;
                    log_state
                        .database
                        .update_with_id(log.id, unsafe {
                            std::slice::from_raw_parts((&log as *const LogListLog) as *const u8, 64)
                        })
                        .await?;
                    log.asset_id
                }
            };
            let mut path_bytes = [0u8; 512];
            let path_length = {
                let mut unwritten = &mut path_bytes[..];
                std::io::Write::write_fmt(
                    &mut unwritten,
                    format_args!("{}/{asset_id}.txt", log_state.media_dir),
                )
                .map_err(|_| "the log path is longer than 512 bytes")?;
                512 - unwritten.len()
            };
            let path = std::str::from_utf8(&path_bytes[..path_length])
                .map_err(|_| "the log path is not utf-8")?;
            let mut file = tokio::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .await
                .map_err(|_| "the log file could not be opened")?;
            tokio::io::AsyncWriteExt::write_all(&mut file, &entry)
                .await
                .map_err(|_| "the log file could not be written")?;
            Ok(())
        }
        .await;
        drop(writer);
        match saved {
            Ok(()) => {}
            Err(error) => {
                tracing::warn!(
                    user = user_id,
                    error,
                    "this request is not in the saved log"
                )
            }
        }
    }
    match status.is_client_error() || status.is_server_error() {
        true => {
            let (parts, body) = response.into_parts();
            let bytes = match axum::body::to_bytes(body, usize::MAX).await {
                Ok(bytes) => bytes,
                Err(_) => axum::body::Bytes::new(),
            };
            let error = String::from_utf8_lossy(&bytes);
            match status.is_server_error() {
                true => {
                    tracing::event!(
                        tracing::Level::ERROR, path = % uri, host = % host, method = %
                        method, status = status.as_u16(), duration_ms, ip = % ip, user,
                        name, error = % error,
                    )
                }
                false => {
                    tracing::event!(
                        tracing::Level::WARN, path = % uri, host = % host, method = %
                        method, status = status.as_u16(), duration_ms, ip = % ip, user,
                        name, error = % error,
                    )
                }
            }
            Response::from_parts(parts, axum::body::Body::from(bytes))
        }
        false => {
            tracing::event!(
                tracing::Level::INFO, path = % uri, host = % host, method = % method,
                status = status.as_u16(), duration_ms, ip = % ip, user, name,
            );
            response
        }
    }
}
