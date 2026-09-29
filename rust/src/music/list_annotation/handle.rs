use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_annotation::{MusicListAnnotation, KIND_MUSIC_LIST_ANNOTATION};
pub(crate) async fn list_annotation(
    db_service: &impl DbService,
    wanted: &MusicListAnnotation,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListAnnotation>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_ANNOTATION,
            |music_list_annotation: &MusicListAnnotation| {
                music_list_annotation.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|music_list_annotation| {
            unsafe { music_list_annotation.assume_init_mut() }.list_annotation()
        });
    Ok(count)
}
pub(crate) async fn post_list_annotation(
    db_service: &(impl DbService + IdService),
    body: MusicListAnnotation,
) -> Result<MusicListAnnotation, &'static str> {
    let next_id = db_service.next_id().await;
    let mut music_list_annotation = body;
    music_list_annotation.id = next_id.id();
    music_list_annotation.kind = u16::from(KIND_MUSIC_LIST_ANNOTATION);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&music_list_annotation as *const MusicListAnnotation) as *const u8,
                std::mem::size_of::<MusicListAnnotation>(),
            )
        })
        .await?;
    next_id.commit();
    music_list_annotation.post_list_annotation();
    Ok(music_list_annotation)
}
pub(crate) async fn put_list_annotation(
    db_service: &impl DbService,
    body: MusicListAnnotation,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAnnotation>(body.id).await? {
        Some(_) => {
            let mut music_list_annotation = body;
            music_list_annotation.kind = u16::from(KIND_MUSIC_LIST_ANNOTATION);
            music_list_annotation.put_list_annotation();
            db_service
                .update_with_id(
                    music_list_annotation.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_annotation as *const MusicListAnnotation)
                                as *const u8,
                            std::mem::size_of::<MusicListAnnotation>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_annotation_line_id(
    db_service: &impl DbService,
    id: u64,
    line_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAnnotation>(id).await? {
        Some(mut music_list_annotation) => {
            music_list_annotation.line_id = line_id;
            music_list_annotation.patch_list_annotation_line_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_annotation as *const MusicListAnnotation)
                                as *const u8,
                            std::mem::size_of::<MusicListAnnotation>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_annotation_annotation_type(
    db_service: &impl DbService,
    id: u64,
    annotation_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAnnotation>(id).await? {
        Some(mut music_list_annotation) => {
            music_list_annotation.annotation_type = annotation_type;
            music_list_annotation.patch_list_annotation_annotation_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_annotation as *const MusicListAnnotation)
                                as *const u8,
                            std::mem::size_of::<MusicListAnnotation>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_annotation_value(
    db_service: &impl DbService,
    id: u64,
    value: [u8; 39],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAnnotation>(id).await? {
        Some(mut music_list_annotation) => {
            music_list_annotation.value = value;
            music_list_annotation.patch_list_annotation_value();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&music_list_annotation as *const MusicListAnnotation)
                                as *const u8,
                            std::mem::size_of::<MusicListAnnotation>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
