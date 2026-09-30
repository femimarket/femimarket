use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_part::{MusicListPart, KIND_MUSIC_LIST_PART};
pub(crate) async fn list_part(
    db_service: &impl DbService,
    wanted: &MusicListPart,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListPart>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_PART,
            |music_list_part: &MusicListPart| {
                music_list_part.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|music_list_part| {
            unsafe { music_list_part.assume_init_mut() }.list_part()
        });
    Ok(count)
}
pub(crate) async fn post_list_part(
    db_service: &(impl DbService + IdService),
    body: MusicListPart,
) -> Result<MusicListPart, &'static str> {
    let next_id = db_service.next_id().await;
    let mut music_list_part = body;
    music_list_part.id = next_id.id();
    music_list_part.kind = u16::from(KIND_MUSIC_LIST_PART);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&music_list_part as *const MusicListPart) as *const u8,
                std::mem::size_of::<MusicListPart>(),
            )
        })
        .await?;
    next_id.commit();
    music_list_part.post_list_part();
    Ok(music_list_part)
}
pub(crate) async fn put_list_part(
    db_service: &impl DbService,
    body: MusicListPart,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(body.id).await? {
        Some(_) => {
            let mut music_list_part = body;
            music_list_part.kind = u16::from(KIND_MUSIC_LIST_PART);
            music_list_part.put_list_part();
            db_service
                .update_with_id(
                    music_list_part.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_part_line_id(
    db_service: &impl DbService,
    id: u64,
    line_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(id).await? {
        Some(mut music_list_part) => {
            music_list_part.line_id = line_id;
            music_list_part.patch_list_part_line_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_part_word_id(
    db_service: &impl DbService,
    id: u64,
    word_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(id).await? {
        Some(mut music_list_part) => {
            music_list_part.word_id = word_id;
            music_list_part.patch_list_part_word_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_part_sort(
    db_service: &impl DbService,
    id: u64,
    sort: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(id).await? {
        Some(mut music_list_part) => {
            music_list_part.sort = sort;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_part_start(
    db_service: &impl DbService,
    id: u64,
    start: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(id).await? {
        Some(mut music_list_part) => {
            music_list_part.start = start;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_part_end(
    db_service: &impl DbService,
    id: u64,
    end: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListPart>(id).await? {
        Some(mut music_list_part) => {
            music_list_part.end = end;
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_part as *const MusicListPart) as *const u8,
                            std::mem::size_of::<MusicListPart>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
