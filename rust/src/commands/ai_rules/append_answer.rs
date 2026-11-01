use super::*;
pub(super) async fn append_answer(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    bot: &UserListId,
    post: &ChatListPost,
    bot_file: Option<AssetListFile>,
    answer: &str,
) -> Result<(), &'static str> {
    if answer.contains(FIELD) || answer.contains(ENTRY) || answer.contains('\0') {
        return Err("the answer holds a delimiter of the chat or a zero byte");
    }
    let mut comment_bytes = [0u8; MAX_TEXT_BYTES];
    let mut comment = Written {
        bytes: &mut comment_bytes,
        len: 0,
    };
    write!(
        comment,
        "{}{}{}{}",
        chrono::Utc::now().timestamp_millis(),
        FIELD,
        answer,
        NO_PHOTO_REACTION_OR_QUOTE
    )
    .map_err(|_| "the answer is longer than 65,536 bytes")?;
    match bot_file {
        Some(bot_file) => {
            let mut file_name_bytes = [0u8; 24];
            let file_name = bot_file.file_name(&mut file_name_bytes)?;
            let mut path_bytes = [0u8; 1024];
            let mut path = Written {
                bytes: &mut path_bytes,
                len: 0,
            };
            write!(path, "{}/{}", media_dir, file_name).map_err(|_| OVERFLOW)?;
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
        }
        None => {
            let file = crate::asset::list_file::handle::post_list_file(
                db_service,
                media_dir,
                bot.id,
                AssetListFile::ASSET_TYPE_TEXT,
                AssetListFile::MIME_TEXT_PLAIN,
                &comment.bytes[..comment.len],
            )
            .await?;
            let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
            reply.post_id = post.id;
            reply.user_id = bot.id;
            reply.asset_id = file.id;
            crate::chat::list_reply::handle::post_list_reply(
                db_service,
                bot.id,
                UserListId::USER_TYPE_BOT,
                reply,
            )
            .await?;
        }
    }
    Ok(())
}
