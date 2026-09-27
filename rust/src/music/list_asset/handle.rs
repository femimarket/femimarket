use crate::db_service::DbService;
use crate::id_service::IdService;
use tokio::io::AsyncRead;

use crate::music::list_asset::{MusicListAsset, KIND_MUSIC_LIST_ASSET};

pub(crate) async fn list_asset(db_service: &impl DbService, wanted: &MusicListAsset, ops: u64) -> Result<Vec<MusicListAsset>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAsset>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_ASSET,
            |asset: &MusicListAsset| {
                asset.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|asset| unsafe { asset.assume_init_mut() }.list_asset());
    Ok(found[..count].iter().map(|asset| unsafe { asset.assume_init_read() }).collect())
}

pub(crate) async fn post_list_asset(
    db_service: &(impl DbService + IdService),
    fs_url: &str,
    body: MusicListAsset,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<MusicListAsset, Box<dyn std::error::Error + Send + Sync>> {
    let mut name_bytes = [0u8; 39];
    name_bytes.get_mut(..name.len()).ok_or("name is longer than 39 bytes")?.copy_from_slice(name.as_bytes());
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<MusicListAsset>; 1000]>::new_uninit().assume_init() };
    if db_service
        .filter1000(KIND_MUSIC_LIST_ASSET, |asset: &MusicListAsset| asset.name == name_bytes, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?
        != 0
    {
        return Err(format!("asset '{name}' already exists").into());
    }

    let mut file = tokio::fs::File::create(std::path::Path::new(fs_url).join(&name)).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let next_id = db_service.next_id().await;
    let mut asset = body;
    asset.id = next_id.id();
    asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
    asset.name = name_bytes;
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    asset.post_list_asset();
    Ok(asset)
}

pub(crate) async fn put_list_asset(db_service: &impl DbService, body: MusicListAsset) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListAsset>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut asset = body;
            asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
            asset.put_list_asset();
            db_service.update_with_id(asset.id, unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_asset_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListAsset>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut asset) => {
            asset.user_id = user_id;
            asset.patch_list_asset_user_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_asset_asset_type(db_service: &impl DbService, id: u64, asset_type: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListAsset>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut asset) => {
            asset.asset_type = asset_type;
            asset.patch_list_asset_asset_type();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_asset_name(db_service: &impl DbService, id: u64, name: [u8; 39]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<MusicListAsset>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut asset) => {
            asset.name = name;
            asset.patch_list_asset_name();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&asset as *const MusicListAsset) as *const u8, std::mem::size_of::<MusicListAsset>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
