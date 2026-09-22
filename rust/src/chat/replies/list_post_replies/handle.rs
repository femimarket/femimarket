use crate::db_service::DbService;

use crate::chat::replies::Reply;

pub(crate) async fn list_post_replies(db_service: &impl DbService, post_id: i64) -> Result<Vec<Reply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut replies = db_service.filter1::<Reply, i64>("post_id", post_id).await?;
    replies.sort_by_key(|reply| reply.created_at);
    Ok(replies)
}
