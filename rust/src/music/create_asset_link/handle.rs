use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::music::create_asset_link::MusicCreateAssetLink;
use crate::music::list_asset_link::{MusicListAssetLink, KIND_MUSIC_LIST_ASSET_LINK};

pub(crate) async fn create_asset_link(db_service: &(impl DbService + IdService), body: MusicCreateAssetLink) -> Result<MusicListAssetLink, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut asset_link: MusicListAssetLink = unsafe { std::mem::zeroed() };
    asset_link.id = next_id.id();
    asset_link.kind = u16::from(KIND_MUSIC_LIST_ASSET_LINK);
    asset_link.a_id = body.a_id;
    asset_link.b_id = body.b_id;
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&asset_link as *const MusicListAssetLink) as *const u8, std::mem::size_of::<MusicListAssetLink>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(asset_link)
}
