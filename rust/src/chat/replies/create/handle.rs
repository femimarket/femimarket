use crate::db_service::DbService;
use crate::id_service::IdService;

use super::ReplyCreate;
use crate::chat::replies::Reply;

pub(crate) async fn create(db_service: &impl DbService, id_service: &mut impl IdService, user_id: i64, body: ReplyCreate) -> Result<Option<Reply>, Box<dyn std::error::Error + Send + Sync>> {
    let id = id_service.next_id().await?;
    let now = chrono::Utc::now();
    let reply = db_service
        .create_with_id::<Reply>(serde_json::json!({
            "id": id,
            "post_id": body.post_id,
            "user_id": user_id,
            "body": body.body,
            "created_at": now,
            "updated_at": now,
        }))
        .await?;
    id_service.commit_id().await?;
    Ok(Some(reply))
}
