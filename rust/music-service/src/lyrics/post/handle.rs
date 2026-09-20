use db_service::DbService;
use id_service::surreal::SurrealIdService;
use id_service::IdService;

use crate::commands::serve::AppState;
use crate::lyrics::Lyrics;

pub(crate) async fn post(state: &AppState, body: super::LyricsPost) -> Result<Lyrics, Box<dyn std::error::Error + Send + Sync>> {
    let mut id_service = SurrealIdService::new(state.db.clone(), state.lock.clone());
    let lyrics = state
        .db_service
        .create_with_id("lyrics", Lyrics { id: id_service.next_id("lyrics").await?, lyrics: body.lyrics })
        .await?;
    id_service.commit_id().await?;
    Ok(lyrics)
}
