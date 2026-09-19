use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::replies::Reply;

pub(crate) async fn post_id(db_service: &SurrealDbService, post_id: i64) -> Result<Vec<Reply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut replies = db_service.filter1::<Reply, i64>("replies", "post_id", post_id).await?;
    replies.sort_by_key(|reply| reply.created_at);
    Ok(replies)
}
