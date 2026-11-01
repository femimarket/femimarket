// use crate::db_service::DbService;
// use crate::id_service::IdService;
// use tokio::io::AsyncRead;

// use crate::commands::serve::AppState;
// use crate::music::list_asset::{MusicListAsset, KIND_MUSIC_LIST_ASSET};

// pub(crate) async fn upload_image(
//     state: &AppState,
//     user_id: u64,
//     name: String,
//     mut reader: impl AsyncRead + Unpin,
// ) -> Result<Option<MusicListAsset>, Box<dyn std::error::Error + Send + Sync>> {
//     let mut name_bytes = [0u8; 16];
//     name_bytes.get_mut(..name.len()).ok_or("name is longer than 16 bytes")?.copy_from_slice(name.as_bytes());
//     let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAsset>; 1000]>::new_uninit().assume_init() };
//     if state
//         .database
//         .filter1000(KIND_MUSIC_LIST_ASSET, |asset: &MusicListAsset| asset.name == name_bytes, &mut found)
//         .await
//         .map_err(|error| format!("{error:?}"))?
//         != 0
//     {
//         return Ok(None);
//     }
//
//     let mut file = tokio::fs::File::create(std::path::Path::new(&state.media_dir).join(&name)).await?;
//     tokio::io::copy(&mut reader, &mut file).await?;
//
//     let next_id = state.database.next_id().await;
//     let mut asset: MusicListAsset = unsafe { std::mem::zeroed() };
//     asset.id = next_id.id();
//     asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
//     asset.user_id = user_id;
//     asset.asset_type = MusicListAsset::ASSET_TYPE_IMAGE;
//     asset.name = name_bytes;
//     state.database.create_with_id(unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
//     next_id.commit();
//     Ok(Some(asset))
// }
