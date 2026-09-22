use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::commands::serve::AppState;
use crate::music::lyrics::Lyrics;

pub(crate) async fn create(state: &AppState, id_service: &mut impl IdService, body: super::LyricsCreate) -> Result<Lyrics, Box<dyn std::error::Error + Send + Sync>> {
    let id = id_service.next_id().await?;
    let lyrics = state
        .db_service
        .create_with_id::<Lyrics>(serde_json::json!({ "id": id, "lyrics": body.lyrics }))
        .await?;
    id_service.commit_id().await?;
    Ok(lyrics)
}
