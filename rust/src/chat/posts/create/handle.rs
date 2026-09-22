use crate::db_service::DbService;
use crate::id_service::IdService;

use super::PostCreate;
use crate::chat::posts::Post;

pub(crate) async fn create(db_service: &impl DbService, id_service: &mut impl IdService, user_id: i64, body: PostCreate) -> Result<Option<Post>, Box<dyn std::error::Error + Send + Sync>> {
    let id = id_service.next_id().await?;
    let now = chrono::Utc::now();
    let post = db_service
        .create_with_id::<Post>(serde_json::json!({
            "id": id,
            "user_id": user_id,
            "body": body.body,
            "created_at": now,
            "updated_at": now,
        }))
        .await?;
    id_service.commit_id().await?;
    Ok(Some(post))
}
