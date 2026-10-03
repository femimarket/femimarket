use tokio::io::AsyncRead;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::asset::list_file::{AssetListFile, KIND_ASSET_LIST_FILE};
pub(crate) async fn list_file(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &AssetListFile,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<AssetListFile>; 1000],
) -> Result<usize, &'static str> {
    let mut found_can_read: [std::mem::MaybeUninit<
        crate::graph::list_link::GraphListLink,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let can_read_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                    |link: &crate::graph::list_link::GraphListLink| {
                        link.link_type
                            == crate::graph::list_link::GraphListLink::LINK_TYPE_ASSET_CAN_READ
                            && link.b_id == user_id
                    },
                    &mut found_can_read,
                )
                .await?
        }
        _ => 0,
    };
    if can_read_count == 1000 {
        return Err("a read of 1,000 read links is cut short");
    }
    let can_read = unsafe {
        std::slice::from_raw_parts(
            found_can_read.as_ptr() as *const crate::graph::list_link::GraphListLink,
            can_read_count,
        )
    };
    let count = db_service
        .filter1000(
            KIND_ASSET_LIST_FILE,
            |file: &AssetListFile| {
                file.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || file.permission != AssetListFile::PERMISSION_OWNER
                        || file.user_id == user_id
                        || can_read.iter().any(|link| link.a_id == file.id))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|file| unsafe { file.assume_init_mut() }.list_file());
    Ok(count)
}
pub(crate) async fn post_list_file(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    user_id: u64,
    asset_type: u8,
    mime: u8,
    mut reader: impl AsyncRead + Unpin,
) -> Result<AssetListFile, &'static str> {
    let next_id = db_service.next_id().await;
    let mut asset: AssetListFile = unsafe { std::mem::zeroed() };
    asset.id = next_id.id();
    asset.kind = u16::from(KIND_ASSET_LIST_FILE);
    asset.user_id = user_id;
    asset.asset_type = asset_type;
    asset.mime = mime;
    let mut file_name_bytes = [0u8; 24];
    let file_name = asset.file_name(&mut file_name_bytes)?;
    tracing::Span::current().record("file", file_name);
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
    media_dir: &str,
    user_id: u64,
    id: u64,
    asset_type: u8,
    mime: u8,
    mut reader: impl AsyncRead + Unpin,
) -> Result<(), &'static str> {
    let asset = match db_service.id::<AssetListFile>(id).await? {
        Some(
            asset,
        ) if asset.kind == u16::from(KIND_ASSET_LIST_FILE)
            && asset.user_id == user_id => asset,
        _ => return Err("no file of this user"),
    };
    if asset.asset_type != asset_type || asset.mime != mime {
        return Err("the new file is not of the stored file's type");
    }
    let mut file_name_bytes = [0u8; 24];
    let file_name = asset.file_name(&mut file_name_bytes)?;
    tracing::Span::current().record("file", file_name);
    let path = std::path::Path::new(media_dir).join(file_name);
    let part = path.with_extension("part");
    let mut file = tokio::fs::File::create(&part)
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
    tokio::fs::rename(&part, &path)
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "asset file could not be replaced"
        })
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
pub(crate) async fn patch_list_file_mime(
    db_service: &impl DbService,
    id: u64,
    mime: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(id).await? {
        Some(mut asset_list_file) => {
            asset_list_file.mime = mime;
            asset_list_file.patch_list_file_mime();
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
pub(crate) async fn patch_list_file_permission(
    db_service: &impl DbService,
    id: u64,
    permission: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<AssetListFile>(id).await? {
        Some(mut asset_list_file) => {
            asset_list_file.permission = permission;
            asset_list_file.patch_list_file_permission();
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
