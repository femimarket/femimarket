use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_genre::{MusicListGenre, KIND_MUSIC_LIST_GENRE};
pub(crate) async fn list_genre(
    db_service: &impl DbService,
    wanted: &MusicListGenre,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListGenre>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_GENRE,
            |music_list_genre: &MusicListGenre| {
                music_list_genre.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|music_list_genre| {
            unsafe { music_list_genre.assume_init_mut() }.list_genre()
        });
    Ok(count)
}
pub(crate) async fn post_list_genre(
    db_service: &(impl DbService + IdService),
    body: MusicListGenre,
) -> Result<MusicListGenre, &'static str> {
    let next_id = db_service.next_id().await;
    let mut music_list_genre = body;
    music_list_genre.id = next_id.id();
    music_list_genre.kind = u16::from(KIND_MUSIC_LIST_GENRE);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&music_list_genre as *const MusicListGenre) as *const u8,
                std::mem::size_of::<MusicListGenre>(),
            )
        })
        .await?;
    next_id.commit();
    music_list_genre.post_list_genre();
    Ok(music_list_genre)
}
pub(crate) async fn put_list_genre(
    db_service: &impl DbService,
    body: MusicListGenre,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListGenre>(body.id).await? {
        Some(_) => {
            let mut music_list_genre = body;
            music_list_genre.kind = u16::from(KIND_MUSIC_LIST_GENRE);
            music_list_genre.put_list_genre();
            db_service
                .update_with_id(
                    music_list_genre.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_genre as *const MusicListGenre) as *const u8,
                            std::mem::size_of::<MusicListGenre>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_genre_value(
    db_service: &impl DbService,
    id: u64,
    value: [u8; 32],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListGenre>(id).await? {
        Some(mut music_list_genre) => {
            music_list_genre.value = value;
            music_list_genre.patch_list_genre_value();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_genre as *const MusicListGenre) as *const u8,
                            std::mem::size_of::<MusicListGenre>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
