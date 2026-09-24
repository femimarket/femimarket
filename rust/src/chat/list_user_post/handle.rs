use crate::db_service::DbService;

use crate::chat::list_post::KIND_CHAT_LIST_POST;
use crate::chat::list_user_post::ChatListUserPost;

pub(crate) async fn list_user_post(db_service: &impl DbService, user_id: u64) -> Result<Vec<ChatListUserPost>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<ChatListUserPost>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_CHAT_LIST_POST, |post: &ChatListUserPost| post.user_id == user_id, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let mut posts = found[..count].iter().map(|post| unsafe { post.assume_init_read() }).collect::<Vec<_>>();
    posts.sort_by_key(|post| post.created_at);
    Ok(posts)
}
