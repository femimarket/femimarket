use crate::db_service::DbService;

use crate::music::list_asset::{MusicListAsset, KIND_MUSIC_LIST_ASSET};

pub(crate) async fn list_asset(db_service: &impl DbService) -> Result<Vec<MusicListAsset>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAsset>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_MUSIC_LIST_ASSET, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|asset| unsafe { asset.assume_init_read() }).collect())
}
