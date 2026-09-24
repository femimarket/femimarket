use crate::db_service::DbService;

use crate::music::list_asset_link::{MusicListAssetLink, KIND_MUSIC_LIST_ASSET_LINK};

pub(crate) async fn list_asset_link(db_service: &impl DbService) -> Result<Vec<MusicListAssetLink>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAssetLink>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_MUSIC_LIST_ASSET_LINK, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|asset_link| unsafe { asset_link.assume_init_read() }).collect())
}
