use super::*;
pub(super) fn append_capped(
    media_dir: &str,
    bot_file: Option<AssetListFile>,
    text: &str,
) -> Result<(), &'static str> {
    let file = bot_file.ok_or("the edit room has no reply file of the bot")?;
    let mut file_name_bytes = [0u8; 24];
    let file_name = file.file_name(&mut file_name_bytes)?;
    let mut path_bytes = [0u8; 1024];
    let mut path = Written {
        bytes: &mut path_bytes,
        len: 0,
    };
    write!(path, "{}/{}", media_dir, file_name).map_err(|_| OVERFLOW)?;
    let mut comment_bytes = [0u8; 1024];
    let mut comment = Written {
        bytes: &mut comment_bytes,
        len: 0,
    };
    write!(
        comment,
        "{}{}{}{}",
        chrono::Utc::now().timestamp_millis(),
        FIELD,
        text,
        NO_PHOTO_REACTION_OR_QUOTE
    )
    .map_err(|_| OVERFLOW)?;
    let mut handle = std::fs::OpenOptions::new()
        .append(true)
        .open(path.text())
        .map_err(|_| "the bot's reply file could not be opened")?;
    std::io::Write::write_all(&mut handle, &comment.bytes[..comment.len])
        .map_err(|_| "the bot's reply file could not be written")
}
