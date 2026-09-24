use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::commands::serve::AppState;
use crate::music::lyrics::MusicLyrics;

pub(crate) async fn create(state: &AppState, body: super::LyricsCreate) -> Result<MusicLyrics, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = state.database.music_list_lyrics().next_id().await;
    let lyrics = MusicLyrics { id: next_id.id(), lyrics: body.lyrics };
    state.database.music_list_lyrics().create_with_id(&lyrics).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(lyrics)
}
