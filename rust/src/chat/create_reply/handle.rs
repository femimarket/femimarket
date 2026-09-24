use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::chat::list_reply::{ChatListReply, KIND_CHAT_LIST_REPLY};

pub(crate) async fn create_reply(db_service: &(impl DbService + IdService), user_id: u64, body: super::ChatCreateReply) -> Result<ChatListReply, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let now = chrono::Utc::now().timestamp();
    let reply = ChatListReply { id: next_id.id(), kind: KIND_CHAT_LIST_REPLY, post_id: body.post_id, user_id, body: body.body, created_at: now, updated_at: now };
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(reply)
}
