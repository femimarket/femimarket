use super::*;
pub(super) async fn report_strategy(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    post_id: u64,
    bot_id: u64,
    time: i64,
    rules_bytes: &[u8],
    day: u8,
    output: &std::process::Output,
    seconds: u64,
) -> Result<(), &'static str> {
    let mut said_bytes = [0u8; MAX_TEXT_BYTES];
    let mut said = Written {
        bytes: &mut said_bytes,
        len: 0,
    };
    rota_report(
        rules_bytes,
        usize::from(day),
        &output.stdout,
        &output.stderr,
        seconds,
        &mut said,
    )?;
    append_bot_comment(db_service, media_dir, post_id, bot_id, time, said.text()).await
}
