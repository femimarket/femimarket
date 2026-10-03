use crate::asset::list_file::AssetListFile;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_post::ChatListPost;
use crate::chat::list_reply::ChatListReply;
use crate::chat::reply::ChatReplyDto;
pub(crate) async fn reply(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    user_id: u64,
    user_type: u8,
    chat_reply_dto: ChatReplyDto,
    reader: impl tokio::io::AsyncRead + Unpin,
) -> Result<String, &'static str> {
    const MAX_MESSAGE_BYTES: u64 = 65536;
    if chat_reply_dto.link_type
        != crate::graph::list_link::GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
    {
        return Err("a chat message follows the chat reply schema only");
    }
    let post = match db_service.id::<ChatListPost>(chat_reply_dto.post_id).await? {
        Some(
            post,
        ) if post.kind == u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST) => post,
        _ => return Err("no such post"),
    };
    if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF
        && post.user_id != user_id
    {
        let mut found_invites: [std::mem::MaybeUninit<
            crate::graph::list_link::GraphListLink,
        >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        let invited = db_service
            .filter1000(
                crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                |link: &crate::graph::list_link::GraphListLink| {
                    link.link_type
                        == crate::graph::list_link::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                        && link.a_id == post.id && link.b_id == user_id
                },
                &mut found_invites,
            )
            .await?;
        if invited == 0 {
            return Err("staff may write only in their own or invited posts");
        }
    }
    let mut tmp_name_bytes = [0u8; 64];
    let mut unwritten = &mut tmp_name_bytes[..];
    std::io::Write::write_fmt(
            &mut unwritten,
            format_args!(
                "chat-reply-{}-{}.part", user_id, chrono::Utc::now().timestamp_micros()
            ),
        )
        .map_err(|_| "the tmp file name is longer than 64 bytes")?;
    let written = 64 - unwritten.len();
    let tmp_name = std::str::from_utf8(&tmp_name_bytes[..written])
        .map_err(|_| "the tmp file name is not utf-8")?;
    let tmp_path = std::env::temp_dir().join(tmp_name);
    let mut tmp = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the message's tmp file could not be created"
        })?;
    let copied = tokio::io::copy(
            &mut tokio::io::AsyncReadExt::take(reader, MAX_MESSAGE_BYTES + 1),
            &mut tmp,
        )
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the message's tmp file could not be written"
        });
    drop(tmp);
    let read = tokio::fs::read(&tmp_path)
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the message's tmp file could not be read"
        });
    tokio::fs::remove_file(&tmp_path)
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the message's tmp file could not be removed"
        })?;
    if copied? > MAX_MESSAGE_BYTES {
        return Err("a chat message is longer than 65,536 bytes");
    }
    let message = read?;
    let message = std::str::from_utf8(&message)
        .map_err(|_| "a chat message is not utf-8")?;
    let fields = message
        .strip_suffix('\u{1e}')
        .ok_or("a chat message does not end with U+001E")?;
    if fields.contains('\u{1e}') || fields.contains('\0') {
        return Err("a chat message holds U+001E or a zero byte inside it");
    }
    if fields.split('\u{1f}').count() != 13 {
        return Err(
            "a chat message is not 13 fields: text, 10 photos, reaction and quote",
        );
    }
    for (index, field) in fields.split('\u{1f}').enumerate() {
        match index {
            1..=10 => {
                field
                    .parse::<u64>()
                    .map_err(|_| "a photo of a chat message is not an asset id")?;
            }
            12 => {
                field
                    .parse::<u64>()
                    .map_err(|_| "the quote of a chat message is not a comment's time")?;
            }
            _ => {}
        }
    }
    let comment = [
        chrono::Utc::now().timestamp_millis().to_string().as_str(),
        "\u{1f}",
        message,
    ]
        .concat();
    let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let reply_count = db_service
        .filter1000(
            crate::chat::list_reply::KIND_CHAT_LIST_REPLY,
            |reply: &ChatListReply| reply.post_id == post.id && reply.user_id == user_id,
            &mut found_replies,
        )
        .await?;
    match reply_count {
        0 => {
            let file = crate::asset::list_file::handle::post_list_file(
                    db_service,
                    media_dir,
                    user_id,
                    AssetListFile::ASSET_TYPE_TEXT,
                    AssetListFile::MIME_TEXT_PLAIN,
                    comment.as_bytes(),
                )
                .await?;
            let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
            reply.post_id = post.id;
            reply.user_id = user_id;
            reply.asset_id = file.id;
            crate::chat::list_reply::handle::post_list_reply(
                    db_service,
                    user_id,
                    user_type,
                    reply,
                )
                .await?;
        }
        1 => {
            let reply = unsafe { found_replies[0].assume_init() };
            let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
                Some(
                    file,
                ) if file.kind
                    == u16::from(crate::asset::list_file::KIND_ASSET_LIST_FILE)
                    && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                    && file.user_id == user_id => file,
                _ => return Err("the writer's reply is not their text file"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = file.file_name(&mut file_name_bytes)?;
            tracing::Span::current().record("file", file_name);
            let mut handle = tokio::fs::OpenOptions::new()
                .append(true)
                .open(std::path::Path::new(media_dir).join(file_name))
                .await
                .map_err(|error| {
                    tracing::Span::current()
                        .record("message", tracing::field::display(&error));
                    "the reply file could not be opened"
                })?;
            tokio::io::AsyncWriteExt::write_all(&mut handle, comment.as_bytes())
                .await
                .map_err(|error| {
                    tracing::Span::current()
                        .record("message", tracing::field::display(&error));
                    "the reply file could not be written"
                })?;
        }
        _ => return Err("the writer has more than one reply on this post"),
    }
    Ok(comment)
}
