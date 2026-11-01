use crate::rota::generate::RotaGenerateDto;
pub(crate) async fn generate(
    db_service: &(impl crate::db_service::DbService + crate::id_service::IdService),
    media_dir: &str,
    rota_model: &str,
    user_id: u64,
    user_type: u8,
    rota_generate_dto: RotaGenerateDto,
) -> Result<(), &'static str> {
    crate::commands::generate_rota::command(
        db_service,
        media_dir,
        rota_model,
        user_id,
        user_type,
        rota_generate_dto.post_id,
        rota_generate_dto.records_text_id,
        rota_generate_dto.strictness,
        rota_generate_dto.favor,
        rota_generate_dto.lawless,
        rota_generate_dto.compute,
    )
    .await
}
