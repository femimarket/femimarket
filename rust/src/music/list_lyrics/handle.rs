use crate::db_service::DbService;

use crate::music::list_lyrics::{MusicListLyrics, KIND_MUSIC_LIST_LYRICS};

pub(crate) async fn list_lyrics(db_service: &impl DbService) -> Result<Vec<MusicListLyrics>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListLyrics>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_MUSIC_LIST_LYRICS, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|lyrics| unsafe { lyrics.assume_init_read() }).collect())
}
