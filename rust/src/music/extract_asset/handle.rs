use crate::db_service::DbService;
use crate::music::extract_asset::MusicExtractAssetDto;
pub(crate) async fn extract_asset(
    db_service: &impl DbService,
    media_dir: &str,
    music_extract_asset_dto: MusicExtractAssetDto,
) -> Result<Vec<u8>, &'static str> {
    crate::commands::extract_asset::command(
            db_service,
            media_dir,
            music_extract_asset_dto.asset_id,
            music_extract_asset_dto.extract_type,
        )
        .await
}
