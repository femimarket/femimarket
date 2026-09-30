use tokio::io::AsyncRead;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::asset::list_file::{AssetListFile, KIND_ASSET_LIST_FILE};
pub(crate) async fn list_file(
    db_service: &impl DbService,
    wanted: &AssetListFile,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<AssetListFile>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_ASSET_LIST_FILE,
            |asset_list_file: &AssetListFile| {
                asset_list_file.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|asset_list_file| {
            unsafe { asset_list_file.assume_init_mut() }.list_file()
        });
    Ok(count)
}
pub(crate) async fn post_list_file(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    user_id: u64,
    asset_type: u8,
    name: [u8; 39],
    mut reader: impl AsyncRead + Unpin,
) -> Result<AssetListFile, &'static str> {
    let name_len = match name.iter().position(|byte| *byte == 0) {
        Some(len) => len,
        None => name.len(),
    };
    let file_name = std::str::from_utf8(&name[..name_len])
        .map_err(|_| "asset name is not utf-8")?;
    let mut found: [std::mem::MaybeUninit<AssetListFile>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    if db_service
        .filter1000(
            KIND_ASSET_LIST_FILE,
            |asset: &AssetListFile| asset.name == name,
            &mut found,
        )
        .await? != 0
    {
        tracing::Span::current().record("message", tracing::field::display(file_name));
        return Err("asset name already exists");
    }
    let mut file = tokio::fs::File::create(
            std::path::Path::new(media_dir).join(file_name),
        )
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
    let mut asset: AssetListFile = unsafe { std::mem::zeroed() };
    asset.id = next_id.id();
    asset.kind = u16::from(KIND_ASSET_LIST_FILE);
    asset.user_id = user_id;
    asset.asset_type = asset_type;
    asset.name = name;
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts((&asset as *const AssetListFile) as *const u8, 64)
        })
        .await?;
    next_id.commit();
    asset.post_list_file();
    Ok(asset)
}
pub(crate) async fn put_list_file(
    db_service: &impl DbService,
    body: AssetListFile,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(body.id).await? {
        Some(_) => {
            let mut asset_list_file = body;
            asset_list_file.kind = u16::from(KIND_ASSET_LIST_FILE);
            asset_list_file.put_list_file();
            db_service
                .update_with_id(
                    asset_list_file.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_list_file as *const AssetListFile) as *const u8,
                            std::mem::size_of::<AssetListFile>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_file_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(id).await? {
        Some(mut asset_list_file) => {
            asset_list_file.user_id = user_id;
            asset_list_file.patch_list_file_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_list_file as *const AssetListFile) as *const u8,
                            std::mem::size_of::<AssetListFile>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_file_asset_type(
    db_service: &impl DbService,
    id: u64,
    asset_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(id).await? {
        Some(mut asset_list_file) => {
            asset_list_file.asset_type = asset_type;
            asset_list_file.patch_list_file_asset_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_list_file as *const AssetListFile) as *const u8,
                            std::mem::size_of::<AssetListFile>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_file_name(
    db_service: &impl DbService,
    id: u64,
    name: [u8; 39],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(id).await? {
        Some(mut asset_list_file) => {
            asset_list_file.name = name;
            asset_list_file.patch_list_file_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&asset_list_file as *const AssetListFile) as *const u8,
                            std::mem::size_of::<AssetListFile>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
