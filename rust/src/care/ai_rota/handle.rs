use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::ai_rota::CareAiRotaDto;
pub(crate) async fn ai_rota(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    user_id: u64,
    care_ai_rota_dto: CareAiRotaDto,
) -> Result<Vec<u8>, &'static str> {
    crate::commands::ai_rota::command(
            db_service,
            media_dir,
            anthropic_url,
            anthropic_api_key,
            anthropic_model,
            user_id,
            care_ai_rota_dto.asset_id,
            care_ai_rota_dto.rota_id,
            care_ai_rota_dto.availability,
        )
        .await
}
