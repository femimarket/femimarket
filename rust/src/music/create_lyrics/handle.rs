use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::commands::serve::AppState;
use crate::music::list_lyrics::{MusicListLyrics, KIND_MUSIC_LIST_LYRICS};

pub(crate) async fn create_lyrics(state: &AppState, body: super::MusicCreateLyrics) -> Result<MusicListLyrics, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = state.database.music_list_lyrics().next_id().await;
    let lyrics = MusicListLyrics { id: next_id.id(), kind: KIND_MUSIC_LIST_LYRICS, lyrics: body.lyrics };
    state.database.music_list_lyrics().create_with_id(unsafe { std::slice::from_raw_parts((&lyrics as *const MusicListLyrics) as *const u8, std::mem::size_of::<MusicListLyrics>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(lyrics)
}
