use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::music::create_asset_link::MusicCreateAssetLink;
use crate::music::list_asset_link::MusicListAssetLink;

pub(crate) async fn create_asset_link(db_service: &(impl DbService + IdService), body: MusicCreateAssetLink) -> Result<MusicListAssetLink, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let asset_link = MusicListAssetLink { id: next_id.id(), a_id: body.a_id, b_id: body.b_id };
    db_service.create_with_id(&asset_link).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(asset_link)
}
