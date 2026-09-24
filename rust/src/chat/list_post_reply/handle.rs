use crate::db_service::DbService;

use crate::chat::list_post_reply::ChatListPostReply;
use crate::chat::list_reply::KIND_CHAT_LIST_REPLY;

pub(crate) async fn list_post_reply(db_service: &impl DbService, post_id: u64) -> Result<Vec<ChatListPostReply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<ChatListPostReply>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_CHAT_LIST_REPLY, |reply: &ChatListPostReply| reply.post_id == post_id, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let mut replies = found[..count].iter().map(|reply| unsafe { reply.assume_init_read() }).collect::<Vec<_>>();
    replies.sort_by_key(|reply| reply.created_at);
    Ok(replies)
}
