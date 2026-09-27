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
            |line: &MusicListLine| { line.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|line| unsafe { line.assume_init_mut() }.list_line());
    Ok(count)
}
pub(crate) async fn post_list_line(
    db_service: &(impl DbService + IdService),
    body: MusicListLine,
) -> Result<MusicListLine, &'static str> {
    let next_id = db_service.next_id().await;
    let mut line = body;
    line.id = next_id.id();
    line.kind = u16::from(KIND_MUSIC_LIST_LINE);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&line as *const MusicListLine) as *const u8,
                std::mem::size_of::<MusicListLine>(),
            )
        })
        .await?;
    next_id.commit();
    line.post_list_line();
    Ok(line)
}
pub(crate) async fn put_list_line(
    db_service: &impl DbService,
    body: MusicListLine,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListLine>(body.id).await? {
        Some(_) => {
            let mut line = body;
            line.kind = u16::from(KIND_MUSIC_LIST_LINE);
            line.put_list_line();
            db_service
                .update_with_id(
                    line.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&line as *const MusicListLine) as *const u8,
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
        Some(mut line) => {
            line.lyrics_id = lyrics_id;
            line.patch_list_line_lyrics_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&line as *const MusicListLine) as *const u8,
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
        Some(mut line) => {
            line.text = text;
            line.patch_list_line_text();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&line as *const MusicListLine) as *const u8,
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
