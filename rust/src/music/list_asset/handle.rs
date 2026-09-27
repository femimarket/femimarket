use tokio::io::AsyncRead;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::music::list_asset::{MusicListAsset, KIND_MUSIC_LIST_ASSET};
pub(crate) async fn list_asset(
    db_service: &impl DbService,
    wanted: &MusicListAsset,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<MusicListAsset>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_MUSIC_LIST_ASSET,
            |asset: &MusicListAsset| { asset.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|asset| unsafe { asset.assume_init_mut() }.list_asset());
    Ok(count)
}
pub(crate) async fn post_list_asset(
    db_service: &(impl DbService + IdService),
    fs_url: &str,
    user_id: u64,
    asset_type: u8,
    name: [u8; 16],
    mut reader: impl AsyncRead + Unpin,
) -> Result<MusicListAsset, &'static str> {
    let name_len = match name.iter().position(|byte| *byte == 0) {
        Some(len) => len,
        None => name.len(),
    };
    let file_name = std::str::from_utf8(&name[..name_len])
        .map_err(|_| "asset name is not utf-8")?;
    let mut found: [std::mem::MaybeUninit<MusicListAsset>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    if db_service
        .filter1000(
            KIND_MUSIC_LIST_ASSET,
            |asset: &MusicListAsset| asset.name == name,
            &mut found,
        )
        .await? != 0
    {
        tracing::Span::current().record("message", tracing::field::display(file_name));
        return Err("asset name already exists");
    }
    let mut file = tokio::fs::File::create(std::path::Path::new(fs_url).join(file_name))
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "asset file could not be created"
        })?;
    tokio::io::copy(&mut reader, &mut file)
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "asset file could not be written"
        })?;
    let next_id = db_service.next_id().await;
    let mut asset: MusicListAsset = unsafe { std::mem::zeroed() };
    asset.id = next_id.id();
    asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
    asset.user_id = user_id;
    asset.asset_type = asset_type;
    asset.name = name;
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&asset as *const MusicListAsset) as *const u8,
                std::mem::size_of::<MusicListAsset>(),
            )
        })
        .await?;
    next_id.commit();
    asset.post_list_asset();
    Ok(asset)
}
pub(crate) async fn put_list_asset(
    db_service: &impl DbService,
    body: MusicListAsset,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAsset>(body.id).await? {
        Some(_) => {
            let mut asset = body;
            asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
            asset.put_list_asset();
            db_service
                .update_with_id(
                    asset.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset as *const MusicListAsset) as *const u8,
                            std::mem::size_of::<MusicListAsset>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_asset_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAsset>(id).await? {
        Some(mut asset) => {
            asset.user_id = user_id;
            asset.patch_list_asset_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset as *const MusicListAsset) as *const u8,
                            std::mem::size_of::<MusicListAsset>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_asset_asset_type(
    db_service: &impl DbService,
    id: u64,
    asset_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAsset>(id).await? {
        Some(mut asset) => {
            asset.asset_type = asset_type;
            asset.patch_list_asset_asset_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset as *const MusicListAsset) as *const u8,
                            std::mem::size_of::<MusicListAsset>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_asset_name(
    db_service: &impl DbService,
    id: u64,
    name: [u8; 16],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<MusicListAsset>(id).await? {
        Some(mut asset) => {
            asset.name = name;
            asset.patch_list_asset_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset as *const MusicListAsset) as *const u8,
                            std::mem::size_of::<MusicListAsset>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
