use crate::rota::ai_rules::RotaAiRulesDto;
pub(crate) async fn ai_rules(
    db_service: &(impl crate::db_service::DbService + crate::id_service::IdService),
    media_dir: &str,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    rota_model: &str,
    rota_edit_chars: usize,
    user_id: u64,
    user_type: u8,
    rota_ai_rules_dto: RotaAiRulesDto,
) -> Result<(), &'static str> {
    crate::commands::ai_rules::command(
        db_service,
        media_dir,
        anthropic_url,
        anthropic_api_key,
        anthropic_model,
        rota_model,
        rota_edit_chars,
        user_id,
        user_type,
        rota_ai_rules_dto.post_id,
    )
    .await
}
