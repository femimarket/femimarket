use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_asset_link::{MusicListAssetLink, KIND_MUSIC_LIST_ASSET_LINK};
pub(crate) async fn list_asset_link(
    db_service: &impl DbService,
    wanted: &MusicListAssetLink,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListAssetLink>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_ASSET_LINK,
            |asset_link: &MusicListAssetLink| { asset_link.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|asset_link| {
            unsafe { asset_link.assume_init_mut() }.list_asset_link()
        });
    Ok(count)
}
pub(crate) async fn post_list_asset_link(
    db_service: &(impl DbService + IdService),
    body: MusicListAssetLink,
) -> Result<MusicListAssetLink, &'static str> {
    let next_id = db_service.next_id().await;
    let mut asset_link = body;
    asset_link.id = next_id.id();
    asset_link.kind = u16::from(KIND_MUSIC_LIST_ASSET_LINK);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&asset_link as *const MusicListAssetLink) as *const u8,
                std::mem::size_of::<MusicListAssetLink>(),
            )
        })
        .await?;
    next_id.commit();
    asset_link.post_list_asset_link();
    Ok(asset_link)
}
pub(crate) async fn put_list_asset_link(
    db_service: &impl DbService,
    body: MusicListAssetLink,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAssetLink>(body.id).await? {
        Some(_) => {
            let mut asset_link = body;
            asset_link.kind = u16::from(KIND_MUSIC_LIST_ASSET_LINK);
            asset_link.put_list_asset_link();
            db_service
                .update_with_id(
                    asset_link.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_link as *const MusicListAssetLink) as *const u8,
                            std::mem::size_of::<MusicListAssetLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_asset_link_a_id(
    db_service: &impl DbService,
    id: u64,
    a_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAssetLink>(id).await? {
        Some(mut asset_link) => {
            asset_link.a_id = a_id;
            asset_link.patch_list_asset_link_a_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_link as *const MusicListAssetLink) as *const u8,
                            std::mem::size_of::<MusicListAssetLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_asset_link_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAssetLink>(id).await? {
        Some(mut asset_link) => {
            asset_link.b_id = b_id;
            asset_link.patch_list_asset_link_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_link as *const MusicListAssetLink) as *const u8,
                            std::mem::size_of::<MusicListAssetLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
