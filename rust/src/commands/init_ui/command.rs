use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    ui_dir: &std::path::Path,
    ui_public: &str,
    asset_dir: &std::path::Path,
) -> Result<(), &'static str> {
    use tokio_util::bytes::BufMut;
    let assets = std::fs::read_dir(asset_dir)
        .map_err(|error| {
            tracing::error!(% error, asset_dir = % asset_dir.display(), "init_ui");
            "the asset folder does not open"
        })?;
    for found in assets {
        let entry = found
            .map_err(|error| {
                tracing::error!(% error, "init_ui");
                "the asset folder does not read"
            })?;
        let file_name = entry.file_name();
        let name = file_name.to_str().ok_or("an asset file's name is not utf-8")?;
        let Some(file_mime) = mime(name) else { continue };
        let asset_type = match file_mime {
            AssetListFile::MIME_VIDEO_MP4 => AssetListFile::ASSET_TYPE_VIDEO,
            _ => AssetListFile::ASSET_TYPE_IMAGE,
        };
        let read = std::fs::read(entry.path())
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "an asset file does not read"
            })?;
        let (bytes, id): (&[u8], u64) = match file_mime == AssetListFile::MIME_VIDEO_MP4
        {
            true => {
                let mut at = 0usize;
                let mut last = 0usize;
                while at < read.len() {
                    let header = read
                        .get(at..at + 8)
                        .ok_or("a video's box header is cut")?;
                    let declared = u32::from_be_bytes(
                        header[..4]
                            .try_into()
                            .map_err(|_| "a video's box size is not 4 bytes")?,
                    ) as usize;
                    let size = match declared {
                        0 => read.len() - at,
                        1 => {
                            u64::from_be_bytes(
                                read
                                    .get(at + 8..at + 16)
                                    .ok_or("a video's large box size is cut")?
                                    .try_into()
                                    .map_err(|_| "a video's large box size is not 8 bytes")?,
                            ) as usize
                        }
                        _ => declared,
                    };
                    if size < 8 || at + size > read.len() {
                        return Err("a video's boxes do not end where the file ends");
                    }
                    last = at;
                    at += size;
                }
                let tail = &read[last..];
                match tail.len() == 24 && &tail[4..8] == b"skip"
                    && tail[8..16] == STAMP[..]
                {
                    true => {
                        (
                            &read[..last],
                            u64::from_le_bytes(
                                tail[16..]
                                    .try_into()
                                    .map_err(|_| "the stamp is not 8 bytes")?,
                            ),
                        )
                    }
                    false => (&read[..], 0),
                }
            }
            false => {
                let (content, stamped) = match read.len() >= 16
                    && read[read.len() - 16..read.len() - 8] == STAMP[..]
                {
                    true => {
                        (
                            &read[..read.len() - 16],
                            u64::from_le_bytes(
                                read[read.len() - 8..]
                                    .try_into()
                                    .map_err(|_| "the stamp is not 8 bytes")?,
                            ),
                        )
                    }
                    false => (&read[..], 0),
                };
                let end: &[u8] = match file_mime {
                    AssetListFile::MIME_IMAGE_PNG => &PNG_END,
                    _ => &JPG_END,
                };
                if !content.ends_with(end) {
                    tracing::error!(name, "init_ui");
                    return Err("a picture does not end with its end marker");
                }
                (content, stamped)
            }
        };
        if id != 0 {
            if let Some(asset) = db_service.id::<AssetListFile>(id).await? {
                let mut file_name_bytes = [0u8; 24];
                let asset_file_name = asset.file_name(&mut file_name_bytes)?;
                let mut path_bytes = [0u8; 512];
                let mut unwritten = &mut path_bytes[..];
                std::io::Write::write_fmt(
                        &mut unwritten,
                        format_args!("{media_dir}/{asset_file_name}"),
                    )
                    .map_err(|_| "the media path is longer than 512 bytes")?;
                let written = 512 - unwritten.len();
                let stored_path = std::str::from_utf8(&path_bytes[..written])
                    .map_err(|_| "the media path is not utf-8")?;
                match std::fs::read(stored_path) {
                    Ok(stored) if asset.asset_type == asset_type && stored == bytes => {
                        continue;
                    }
                    _ => {}
                }
            }
        }
        let file = crate::asset::list_file::handle::post_list_file(
                db_service,
                media_dir,
                0,
                asset_type,
                file_mime,
                bytes,
            )
            .await?;
        let mut source = std::fs::OpenOptions::new()
            .write(true)
            .open(entry.path())
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "an asset file does not open for its stamp"
            })?;
        let skip: [u8; 8] = [0, 0, 0, 24, b's', b'k', b'i', b'p'];
        let header: &[u8] = match file_mime {
            AssetListFile::MIME_VIDEO_MP4 => &skip,
            _ => &[],
        };
        source
            .set_len(bytes.len() as u64)
            .and_then(|_| std::io::Seek::seek(&mut source, std::io::SeekFrom::End(0)))
            .and_then(|_| std::io::Write::write_all(&mut source, header))
            .and_then(|_| std::io::Write::write_all(&mut source, &STAMP))
            .and_then(|_| std::io::Write::write_all(&mut source, &file.id.to_le_bytes()))
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "an asset file does not take its stamp"
            })?;
        tracing::info!(name, asset = file.id, "init_ui installed the asset");
    }
    let stamping = std::fs::read_dir(ui_dir)
        .map_err(|error| {
            tracing::error!(% error, ui_dir = % ui_dir.display(), "init_ui");
            "the ui folder does not open"
        })?;
    for found in stamping {
        let entry = found
            .map_err(|error| {
                tracing::error!(% error, "init_ui");
                "the ui folder does not read"
            })?;
        let file_name = entry.file_name();
        let Some(name) = file_name
            .to_str()
            .ok_or("a screen file's name is not utf-8")?
            .strip_suffix(".hcl") else { continue };
        let source = std::fs::read(entry.path())
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "a screen file does not read"
            })?;
        let text = std::str::from_utf8(&source)
            .map_err(|_| {
                tracing::error!(name, "init_ui");
                "a screen file is not utf-8"
            })?;
        let stamped = screen_id(text)?;
        let body = match stamped {
            Some(id) => {
                if let Some(asset) = db_service.id::<AssetListFile>(id).await? {
                    if asset.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && asset.mime == AssetListFile::MIME_HCL && asset.user_id == 0
                    {
                        continue;
                    }
                }
                &text[text.find('\n').ok_or("a screen file holds only its id line")?
                    + 1..]
            }
            None => text,
        };
        let file = crate::asset::list_file::handle::post_list_file(
                db_service,
                media_dir,
                0,
                AssetListFile::ASSET_TYPE_TEXT,
                AssetListFile::MIME_HCL,
                &b""[..],
            )
            .await?;
        let mut stamp = std::fs::File::create(entry.path())
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "a screen file does not open for its id line"
            })?;
        std::io::Write::write_fmt(&mut stamp, format_args!("id = {}\n", file.id))
            .and_then(|_| std::io::Write::write_all(&mut stamp, body.as_bytes()))
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "a screen file does not take its id line"
            })?;
        tracing::info!(
            name, asset = file.id, "init_ui gave the screen file its id line"
        );
    }
    let folder = std::fs::read_dir(ui_dir)
        .map_err(|error| {
            tracing::error!(% error, ui_dir = % ui_dir.display(), "init_ui");
            "the ui folder does not open"
        })?;
    for found in folder {
        let entry = found
            .map_err(|error| {
                tracing::error!(% error, "init_ui");
                "the ui folder does not read"
            })?;
        let file_name = entry.file_name();
        let Some(name) = file_name
            .to_str()
            .ok_or("a screen file's name is not utf-8")?
            .strip_suffix(".hcl") else { continue };
        let source = std::fs::read(entry.path())
            .map_err(|error| {
                tracing::error!(% error, name, "init_ui");
                "a screen file does not read"
            })?;
        let text = std::str::from_utf8(&source)
            .map_err(|_| {
                tracing::error!(name, "init_ui");
                "a screen file is not utf-8"
            })?;
        let id = screen_id(text)?
            .ok_or("a screen file has no id line after the stamping")?;
        let mut marked = tokio_util::bytes::BytesMut::new().writer();
        let mut parts = text.split("ui(\"");
        std::io::Write::write_all(
                &mut marked,
                parts.next().ok_or("a screen text is empty")?.as_bytes(),
            )
            .map_err(|_| "a screen text does not write")?;
        for part in parts {
            let close = part.find("\")").ok_or("a screen's ui marker is not closed")?;
            let marked_name = &part[..close];
            let mut path_bytes = [0u8; 512];
            let mut unwritten = &mut path_bytes[..];
            std::io::Write::write_fmt(
                    &mut unwritten,
                    format_args!("{}/{marked_name}.hcl", ui_dir.display()),
                )
                .map_err(|_| "a screen path is longer than 512 bytes")?;
            let written = 512 - unwritten.len();
            let path = std::str::from_utf8(&path_bytes[..written])
                .map_err(|_| "a screen path is not utf-8")?;
            let named = std::fs::read(path)
                .map_err(|error| {
                    tracing::error!(% error, marked_name, name, "init_ui");
                    "a ui marker names no screen file"
                })?;
            let named_id = screen_id(
                    std::str::from_utf8(&named)
                        .map_err(|_| "a screen file is not utf-8")?,
                )?
                .ok_or("a ui marker names a screen file with no id line")?;
            std::io::Write::write_fmt(&mut marked, format_args!("\"{named_id}\""))
                .map_err(|_| "a screen text does not write")?;
            std::io::Write::write_all(&mut marked, part[close + 2..].as_bytes())
                .map_err(|_| "a screen text does not write")?;
        }
        let marked_bytes = marked.into_inner();
        let marked_text = std::str::from_utf8(&marked_bytes)
            .map_err(|_| "a screen text is not utf-8")?;
        let mut replaced = tokio_util::bytes::BytesMut::new().writer();
        let mut pieces = marked_text.split("${asset(\"");
        std::io::Write::write_all(
                &mut replaced,
                pieces.next().ok_or("a screen text is empty")?.as_bytes(),
            )
            .map_err(|_| "a screen text does not write")?;
        for piece in pieces {
            let close = piece
                .find("\")}")
                .ok_or("a screen's asset marker is not closed")?;
            let asset_name = &piece[..close];
            mime(asset_name)
                .ok_or("a screen names an asset that is not png, jpg or mp4")?;
            let mut path_bytes = [0u8; 512];
            let mut unwritten = &mut path_bytes[..];
            std::io::Write::write_fmt(
                    &mut unwritten,
                    format_args!("{}/{asset_name}", asset_dir.display()),
                )
                .map_err(|_| "the asset path is longer than 512 bytes")?;
            let written = 512 - unwritten.len();
            let path = std::str::from_utf8(&path_bytes[..written])
                .map_err(|_| "the asset path is not utf-8")?;
            let mut tail = [0u8; 16];
            let mut file = std::fs::File::open(path)
                .map_err(|error| {
                    tracing::error!(% error, asset_name, name, "init_ui");
                    "a screen names an asset that is not in the asset folder"
                })?;
            std::io::Seek::seek(&mut file, std::io::SeekFrom::End(-16))
                .and_then(|_| std::io::Read::read_exact(&mut file, &mut tail))
                .map_err(|error| {
                    tracing::error!(% error, asset_name, name, "init_ui");
                    "an asset's stamp does not read"
                })?;
            if tail[..8] != STAMP[..] {
                tracing::error!(asset_name, name, "init_ui");
                return Err("a screen names an asset that is not installed");
            }
            let asset_id = u64::from_le_bytes(
                tail[8..].try_into().map_err(|_| "the stamp is not 8 bytes")?,
            );
            std::io::Write::write_fmt(
                    &mut replaced,
                    format_args!("{asset_id}.{}", & asset_name[asset_name.len() - 3..]),
                )
                .map_err(|_| "a screen text does not write")?;
            std::io::Write::write_all(&mut replaced, piece[close + 3..].as_bytes())
                .map_err(|_| "a screen text does not write")?;
        }
        let read = replaced.into_inner();
        crate::commands::hcl_to_ast::command(
                std::str::from_utf8(&read).map_err(|_| "a screen text is not utf-8")?,
                &mut std::io::sink(),
            )
            .map_err(|error| {
                tracing::error!(error, name, "init_ui");
                "a screen file does not parse"
            })?;
        let mut asset = db_service
            .id::<AssetListFile>(id)
            .await?
            .ok_or("a screen's asset row is missing")?;
        let mut file_name_bytes = [0u8; 24];
        let asset_file_name = asset.file_name(&mut file_name_bytes)?;
        let mut path_bytes = [0u8; 512];
        let mut unwritten = &mut path_bytes[..];
        std::io::Write::write_fmt(
                &mut unwritten,
                format_args!("{media_dir}/{asset_file_name}"),
            )
            .map_err(|_| "the media path is longer than 512 bytes")?;
        let written = 512 - unwritten.len();
        let path = std::str::from_utf8(&path_bytes[..written])
            .map_err(|_| "the media path is not utf-8")?;
        let same = match std::fs::read(path) {
            Ok(stored) => stored == read,
            Err(_) => false,
        };
        if !same {
            crate::asset::list_file::handle::put_list_file(
                    db_service,
                    media_dir,
                    0,
                    id,
                    AssetListFile::ASSET_TYPE_TEXT,
                    AssetListFile::MIME_HCL,
                    &read[..],
                )
                .await?;
            tracing::info!(name, asset = id, "init_ui updated the screen file");
        }
        let permission = match ui_public.split(',').any(|public| public == name) {
            true => AssetListFile::PERMISSION_PUBLIC,
            false => AssetListFile::PERMISSION_STAFF,
        };
        if asset.permission != permission {
            asset.permission = permission;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset as *const AssetListFile) as *const u8,
                            64,
                        )
                    },
                )
                .await?;
            tracing::info!(
                name, asset = id, permission, "init_ui set the screen file's permission"
            );
        }
    }
    Ok(())
}
