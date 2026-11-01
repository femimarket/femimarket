use super::*;
pub(super) async fn solver_input(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    post_id: u64,
    bot_id: u64,
    time: i64,
    rules_bytes: &[u8],
    travel_bytes: &[u8],
    day: u8,
    data_path: &str,
) -> Result<bool, &'static str> {
    let mut data_bytes = [0u8; MAX_TEXT_BYTES];
    let mut data = Written {
        bytes: &mut data_bytes,
        len: 0,
    };
    let mut said_bytes = [0u8; MAX_TEXT_BYTES];
    let mut said = Written {
        bytes: &mut said_bytes,
        len: 0,
    };
    if !rota_data(
        rules_bytes,
        travel_bytes,
        usize::from(day),
        &mut data,
        &mut said,
    )? {
        append_bot_comment(db_service, media_dir, post_id, bot_id, time, said.text()).await?;
        return Ok(false);
    }
    tokio::fs::write(data_path, &data.bytes[..data.len])
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the solver input could not be written"
        })?;
    Ok(true)
}
