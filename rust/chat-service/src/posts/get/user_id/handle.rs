use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::posts::Post;

pub(crate) async fn user_id(db_service: &SurrealDbService, user_id: i64) -> Result<Vec<Post>, Box<dyn std::error::Error + Send + Sync>> {
    let mut posts = db_service.filter1::<Post, i64>("posts", "user_id", user_id).await?;
    posts.sort_by_key(|post| post.created_at);
    Ok(posts)
}
