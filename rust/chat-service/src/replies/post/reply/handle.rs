use db_service::surreal::SurrealDbService;
use db_service::DbService;
use id_service::surreal::SurrealIdService;
use id_service::IdService;

use super::ReplyPostReply;
use crate::replies::Reply;

pub(crate) async fn reply(db: &surrealdb::Surreal<surrealdb::engine::any::Any>, db_service: &SurrealDbService, lock: std::sync::Arc<tokio::sync::Mutex<()>>, user_id: i64, body: ReplyPostReply) -> Result<Option<Reply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut id_service = SurrealIdService::new(db.clone(), lock);
    let id = id_service.next_id("replies").await?;
    let now = chrono::Utc::now();
    let reply = db_service
        .create_with_id("replies", Reply {
            id,
            post_id: body.post_id,
            user_id,
            body: body.body,
            created_at: now,
            updated_at: now,
        })
        .await?;
    id_service.commit_id().await?;
    Ok(Some(reply))
}
