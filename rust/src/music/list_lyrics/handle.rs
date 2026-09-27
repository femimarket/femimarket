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
            |music_list_lyrics: &MusicListLyrics| {
                music_list_lyrics.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|music_list_lyrics| {
            unsafe { music_list_lyrics.assume_init_mut() }.list_lyrics()
        });
    Ok(count)
}
pub(crate) async fn post_list_lyrics(
    db_service: &(impl DbService + IdService),
    body: MusicListLyrics,
) -> Result<MusicListLyrics, &'static str> {
    let next_id = db_service.next_id().await;
    let mut music_list_lyrics = body;
    music_list_lyrics.id = next_id.id();
    music_list_lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&music_list_lyrics as *const MusicListLyrics) as *const u8,
                std::mem::size_of::<MusicListLyrics>(),
            )
        })
        .await?;
    next_id.commit();
    music_list_lyrics.post_list_lyrics();
    Ok(music_list_lyrics)
}
pub(crate) async fn put_list_lyrics(
    db_service: &impl DbService,
    body: MusicListLyrics,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLyrics>(body.id).await? {
        Some(_) => {
            let mut music_list_lyrics = body;
            music_list_lyrics.kind = u16::from(KIND_MUSIC_LIST_LYRICS);
            music_list_lyrics.put_list_lyrics();
            db_service
                .update_with_id(
                    music_list_lyrics.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_lyrics as *const MusicListLyrics) as *const u8,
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
        Some(mut music_list_lyrics) => {
            music_list_lyrics.asset_id = asset_id;
            music_list_lyrics.patch_list_lyrics_asset_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_lyrics as *const MusicListLyrics) as *const u8,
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
        Some(mut music_list_lyrics) => {
            music_list_lyrics.lyrics_id = lyrics_id;
            music_list_lyrics.patch_list_lyrics_lyrics_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_lyrics as *const MusicListLyrics) as *const u8,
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
