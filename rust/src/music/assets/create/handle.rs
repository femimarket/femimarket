use crate::db_service::DbService;
use crate::id_service::IdService;
use id3::frame::PictureType;
use id3::Tag;
use tokio::io::AsyncRead;

use crate::music::asset_links::AssetLink;
use crate::music::assets::Asset;
use crate::commands::serve::AppState;

// bytes go straight to disk, never held whole in ram. rows come last: a row
// pointing at a file that never finished is the failure mode to avoid.
// the medium is sniffed from the stored bytes (extensions lie), then each
// medium runs its own arm: audio reads its id3 back — a front-cover picture
// becomes its own asset row, connected through asset_links. what a connection
// means is already said by each side's asset_type — the link itself stays dumb.
pub(crate) async fn create(
    state: &AppState,
    user_id: u64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Option<Asset>, Box<dyn std::error::Error + Send + Sync>> {
    let mut name_bytes = [0u8; 64];
    name_bytes.get_mut(..name.len()).ok_or("name is longer than 64 bytes")?.copy_from_slice(name.as_bytes());
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<Asset>; 1000]>::new_uninit().assume_init() };
    if state
        .database
        .assets
        .filter1000(|asset: &Asset| asset.name == name_bytes, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?
        != 0
    {
        return Ok(None);
    }

    let path = std::path::Path::new(&state.fs_url).join(&name);
    let mut file = tokio::fs::File::create(&path).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let next_id = state.database.music_list_asset().next_id().await;
    let asset = Asset { id: next_id.id(), user_id, name: name_bytes, asset_type: Asset::ASSET_TYPE_SONG };
    state.database.music_list_asset().create_with_id(&asset).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();

    if let Ok(tag) = Tag::read_from_path(&path) {
        if let Some(picture) = tag.pictures().find(|p| p.picture_type == PictureType::CoverFront) {
            if let Some(kind) = infer::get(&picture.data) {
                let cover_name = format!("{name}-front_cover.{}", kind.extension());
                let mut cover_name_bytes = [0u8; 64];
                cover_name_bytes.get_mut(..cover_name.len()).ok_or("cover name is longer than 64 bytes")?.copy_from_slice(cover_name.as_bytes());
                if state
                    .database
                    .assets
                    .filter1000(|asset: &Asset| asset.name == cover_name_bytes, &mut found)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    == 0
                {
                    tokio::fs::write(std::path::Path::new(&state.fs_url).join(&cover_name), &picture.data).await?;
                    let cover_next_id = state.database.music_list_asset().next_id().await;
                    let cover = Asset { id: cover_next_id.id(), user_id, name: cover_name_bytes, asset_type: Asset::ASSET_TYPE_FRONT_COVER };
                    state.database.music_list_asset().create_with_id(&cover).await.map_err(|error| format!("{error:?}"))?;
                    cover_next_id.commit();
                    let link_next_id = state.database.asset_links.next_id().await;
                    state
                        .database
                        .asset_links
                        .create_with_id(&AssetLink { id: link_next_id.id(), a_id: asset.id, b_id: cover.id })
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    link_next_id.commit();
                }
            }
        }
    }

    Ok(Some(asset))
}
