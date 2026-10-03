use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::ai_clock_out::CareAiClockOutDto;
pub(crate) async fn ai_clock_out(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    user_id: u64,
    care_ai_clock_out_dto: CareAiClockOutDto,
) -> Result<(), &'static str> {
    crate::commands::ai_clock_out::command(
            db_service,
            media_dir,
            anthropic_url,
            anthropic_api_key,
            anthropic_model,
            user_id,
            care_ai_clock_out_dto.post_id,
            care_ai_clock_out_dto.shift_id,
            care_ai_clock_out_dto.lat,
            care_ai_clock_out_dto.lon,
            care_ai_clock_out_dto.photo_asset_id,
        )
        .await
}
