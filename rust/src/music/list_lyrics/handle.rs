use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::music::list_lyrics::{MusicListLyrics, KIND_MUSIC_LIST_LYRICS};

pub(crate) async fn list_lyrics(db_service: &impl DbService, wanted: &MusicListLyrics, ops: u64) -> Result<Vec<MusicListLyrics>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListLyrics>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_LYRICS,
            |lyrics: &MusicListLyrics| {
                lyrics.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|lyrics| unsafe { lyrics.assume_init_mut() }.list_lyrics());
    Ok(found[..count].iter().map(|lyrics| unsafe { lyrics.assume_init_read() }).collect())
}

pub(crate) async fn post_list_lyrics(db_service: &(impl DbService + IdService), body: MusicListLyrics) -> Result<MusicListLyrics, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut lyrics = body;
    lyrics.id = next_id.id();
    lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&lyrics as *const MusicListLyrics) as *const u8, std::mem::size_of::<MusicListLyrics>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    lyrics.post_list_lyrics();
    Ok(lyrics)
}

pub(crate) async fn put_list_lyrics(db_service: &impl DbService, body: MusicListLyrics) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListLyrics>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut lyrics = body;
            lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
            lyrics.put_list_lyrics();
            db_service.update_with_id(lyrics.id, unsafe { std::slice::from_raw_parts((&lyrics as *const MusicListLyrics) as *const u8, std::mem::size_of::<MusicListLyrics>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_lyrics_asset_id(db_service: &impl DbService, id: u64, asset_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListLyrics>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut lyrics) => {
            lyrics.asset_id = asset_id;
            lyrics.patch_list_lyrics_asset_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&lyrics as *const MusicListLyrics) as *const u8, std::mem::size_of::<MusicListLyrics>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_lyrics_lyrics_id(db_service: &impl DbService, id: u64, lyrics_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListLyrics>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut lyrics) => {
            lyrics.lyrics_id = lyrics_id;
            lyrics.patch_list_lyrics_lyrics_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&lyrics as *const MusicListLyrics) as *const u8, std::mem::size_of::<MusicListLyrics>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
