use crate::db_service::DbService;

use crate::chat::posts::Post;

pub(crate) async fn list_user_posts(db_service: &impl DbService, user_id: i64) -> Result<Vec<Post>, Box<dyn std::error::Error + Send + Sync>> {
    let mut posts = db_service.filter1::<Post, i64>("user_id", user_id).await?;
    posts.sort_by_key(|post| post.created_at);
    Ok(posts)
}
