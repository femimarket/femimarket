use crate::db_service::DbService;

use crate::chat::list_reply::{ChatListReply, KIND_CHAT_LIST_REPLY};

pub(crate) async fn list_reply(db_service: &impl DbService) -> Result<Vec<ChatListReply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<ChatListReply>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_CHAT_LIST_REPLY, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut replies = found[..count].iter().map(|reply| unsafe { reply.assume_init_read() }).collect::<Vec<_>>();
    replies.sort_by_key(|reply| reply.created_at);
    Ok(replies)
}
