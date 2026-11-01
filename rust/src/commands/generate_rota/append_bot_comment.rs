use super::*;
pub(super) async fn append_bot_comment(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    post_id: u64,
    bot_id: u64,
    time: i64,
    text: &str,
) -> Result<(), &'static str> {
    if text.contains(FIELD) || text.contains(ENTRY) || text.contains('\0') {
        return Err("the answer holds a delimiter of the chat or a zero byte");
    }
    let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let reply_count = db_service
        .filter1000(
            KIND_CHAT_LIST_REPLY,
            |reply: &ChatListReply| reply.post_id == post_id && reply.user_id == bot_id,
            &mut found_replies,
        )
        .await?;
    if reply_count == 0 {
        return Err("the engine wrote no answer in the chat");
    }
    let reply = unsafe { found_replies[0].assume_init() };
    let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
        Some(file)
            if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                && file.user_id == bot_id =>
        {
            file
        }
        _ => return Err("the bot's reply is not its text file"),
    };
    let mut file_name_bytes = [0u8; 24];
    let file_name = file.file_name(&mut file_name_bytes)?;
    let mut path_bytes = [0u8; 1024];
    let mut path = Written {
        bytes: &mut path_bytes,
        len: 0,
    };
    write!(path, "{}/{}", media_dir, file_name).map_err(|_| OVERFLOW)?;
    let mut comment_bytes = [0u8; MAX_TEXT_BYTES + 64];
    let mut comment = Written {
        bytes: &mut comment_bytes,
        len: 0,
    };
    write!(
        comment,
        "{}{}{}{}",
        time, FIELD, text, NO_PHOTO_REACTION_OR_QUOTE
    )
    .map_err(|_| "the answer is longer than 65,536 bytes")?;
    let mut handle = tokio::fs::OpenOptions::new()
        .append(true)
        .open(path.text())
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the bot's reply file could not be opened"
        })?;
    tokio::io::AsyncWriteExt::write_all(&mut handle, &comment.bytes[..comment.len])
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the bot's reply file could not be written"
        })?;
    Ok(())
}
