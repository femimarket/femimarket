use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::commands::serve::AppState;
use crate::music::list_lyrics::MusicListLyrics;

pub(crate) async fn create_lyrics(state: &AppState, body: super::MusicCreateLyrics) -> Result<MusicListLyrics, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = state.database.list_lyrics.next_id().await;
    let lyrics = MusicListLyrics { id: next_id.id(), lyrics: body.lyrics };
    state.database.list_lyrics.create_with_id(&lyrics).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(lyrics)
}
