use crate::db_service::DbService;
use crate::id_service::IdService;
use tokio::io::AsyncRead;

use crate::commands::serve::AppState;
use crate::music::list_asset::MusicListAsset;

pub(crate) async fn upload_image(
    state: &AppState,
    user_id: u64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Option<MusicListAsset>, Box<dyn std::error::Error + Send + Sync>> {
    let mut name_bytes = [0u8; 64];
    name_bytes.get_mut(..name.len()).ok_or("name is longer than 64 bytes")?.copy_from_slice(name.as_bytes());
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAsset>; 1000]>::new_uninit().assume_init() };
    if state
        .database
        .list_asset
        .filter1000(|asset: &MusicListAsset| asset.name == name_bytes, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?
        != 0
    {
        return Ok(None);
    }

    let mut file = tokio::fs::File::create(std::path::Path::new(&state.fs_url).join(&name)).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let next_id = state.database.list_asset.next_id().await;
    let asset = MusicListAsset { id: next_id.id(), user_id, name: name_bytes, asset_type: MusicListAsset::ASSET_TYPE_FRONT_COVER };
    state.database.list_asset.create_with_id(&asset).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(Some(asset))
}
