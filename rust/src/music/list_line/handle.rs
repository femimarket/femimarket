use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_line::{MusicListLine, KIND_MUSIC_LIST_LINE};
pub(crate) async fn list_line(
    db_service: &impl DbService,
    wanted: &MusicListLine,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListLine>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_LINE,
            |music_list_line: &MusicListLine| {
                music_list_line.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|music_list_line| {
            unsafe { music_list_line.assume_init_mut() }.list_line()
        });
    Ok(count)
}
pub(crate) async fn post_list_line(
    db_service: &(impl DbService + IdService),
    body: MusicListLine,
) -> Result<MusicListLine, &'static str> {
    let next_id = db_service.next_id().await;
    let mut music_list_line = body;
    music_list_line.id = next_id.id();
    music_list_line.kind = u16::from(KIND_MUSIC_LIST_LINE);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&music_list_line as *const MusicListLine) as *const u8,
                std::mem::size_of::<MusicListLine>(),
            )
        })
        .await?;
    next_id.commit();
    music_list_line.post_list_line();
    Ok(music_list_line)
}
pub(crate) async fn put_list_line(
    db_service: &impl DbService,
    body: MusicListLine,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(body.id).await? {
        Some(_) => {
            let mut music_list_line = body;
            music_list_line.kind = u16::from(KIND_MUSIC_LIST_LINE);
            music_list_line.put_list_line();
            db_service
                .update_with_id(
                    music_list_line.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_line as *const MusicListLine) as *const u8,
                            std::mem::size_of::<MusicListLine>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_line_lyrics_id(
    db_service: &impl DbService,
    id: u64,
    lyrics_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(id).await? {
        Some(mut music_list_line) => {
            music_list_line.lyrics_id = lyrics_id;
            music_list_line.patch_list_line_lyrics_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_line as *const MusicListLine) as *const u8,
                            std::mem::size_of::<MusicListLine>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_line_text(
    db_service: &impl DbService,
    id: u64,
    text: [u8; 16],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(id).await? {
        Some(mut music_list_line) => {
            music_list_line.text = text;
            music_list_line.patch_list_line_text();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_line as *const MusicListLine) as *const u8,
                            std::mem::size_of::<MusicListLine>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_line_from_id(
    db_service: &impl DbService,
    id: u64,
    from_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(id).await? {
        Some(mut music_list_line) => {
            music_list_line.from_id = from_id;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_line as *const MusicListLine) as *const u8,
                            std::mem::size_of::<MusicListLine>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_line_sort(
    db_service: &impl DbService,
    id: u64,
    sort: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(id).await? {
        Some(mut music_list_line) => {
            music_list_line.sort = sort;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_line as *const MusicListLine) as *const u8,
                            std::mem::size_of::<MusicListLine>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
