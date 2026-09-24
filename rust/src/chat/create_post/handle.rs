use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::chat::list_post::ChatListPost;

pub(crate) async fn create_post(db_service: &(impl DbService + IdService), user_id: u64, body: super::ChatCreatePost) -> Result<ChatListPost, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let now = chrono::Utc::now().timestamp();
    let post = ChatListPost { id: next_id.id(), user_id, body: body.body, created_at: now, updated_at: now };
    db_service.create_with_id(&post).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(post)
}
