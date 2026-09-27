use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_lyrics::{MusicListLyrics, KIND_MUSIC_LIST_LYRICS};
pub(crate) async fn list_lyrics(
    db_service: &impl DbService,
    wanted: &MusicListLyrics,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListLyrics>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_LYRICS,
            |lyrics: &MusicListLyrics| { lyrics.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|lyrics| unsafe { lyrics.assume_init_mut() }.list_lyrics());
    Ok(count)
}
pub(crate) async fn post_list_lyrics(
    db_service: &(impl DbService + IdService),
    body: MusicListLyrics,
) -> Result<MusicListLyrics, &'static str> {
    let next_id = db_service.next_id().await;
    let mut lyrics = body;
    lyrics.id = next_id.id();
    lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&lyrics as *const MusicListLyrics) as *const u8,
                std::mem::size_of::<MusicListLyrics>(),
            )
        })
        .await?;
    next_id.commit();
    lyrics.post_list_lyrics();
    Ok(lyrics)
}
pub(crate) async fn put_list_lyrics(
    db_service: &impl DbService,
    body: MusicListLyrics,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLyrics>(body.id).await? {
        Some(_) => {
            let mut lyrics = body;
            lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
            lyrics.put_list_lyrics();
            db_service
                .update_with_id(
                    lyrics.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&lyrics as *const MusicListLyrics) as *const u8,
                            std::mem::size_of::<MusicListLyrics>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_lyrics_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLyrics>(id).await? {
        Some(mut lyrics) => {
            lyrics.asset_id = asset_id;
            lyrics.patch_list_lyrics_asset_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&lyrics as *const MusicListLyrics) as *const u8,
                            std::mem::size_of::<MusicListLyrics>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_lyrics_lyrics_id(
    db_service: &impl DbService,
    id: u64,
    lyrics_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLyrics>(id).await? {
        Some(mut lyrics) => {
            lyrics.lyrics_id = lyrics_id;
            lyrics.patch_list_lyrics_lyrics_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&lyrics as *const MusicListLyrics) as *const u8,
                            std::mem::size_of::<MusicListLyrics>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
