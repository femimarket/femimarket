use db_service::surreal::SurrealDbService;
use db_service::DbService;
use id_service::surreal::SurrealIdService;
use id_service::IdService;

use super::PostPostPost;
use crate::posts::Post;

pub(crate) async fn post(db: &surrealdb::Surreal<surrealdb::engine::any::Any>, db_service: &SurrealDbService, lock: std::sync::Arc<tokio::sync::Mutex<()>>, user_id: i64, body: PostPostPost) -> Result<Option<Post>, Box<dyn std::error::Error + Send + Sync>> {
    let mut id_service = SurrealIdService::new(db.clone(), lock);
    let id = id_service.next_id("posts").await?;
    let now = chrono::Utc::now();
    let post = db_service
        .create_with_id("posts", Post {
            id,
            user_id,
            body: body.body,
            created_at: now,
            updated_at: now,
        })
        .await?;
    id_service.commit_id().await?;
    Ok(Some(post))
}
