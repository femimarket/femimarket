pub(super) async fn solve_strategy(
    wanted: bool,
    seed: u8,
    rota_model: &str,
    data_path: &str,
    millis: u64,
    workers: usize,
) -> Result<Option<std::process::Output>, &'static str> {
    if !wanted {
        return Ok(None);
    }
    let output = tokio::process::Command::new("minizinc")
        .args([
            "--solver",
            "cp-sat",
            "--output-mode",
            "json",
            "--intermediate-solutions",
            "--time-limit",
        ])
        .arg(millis.to_string())
        .arg("-p")
        .arg(workers.to_string())
        .arg("-r")
        .arg(seed.to_string())
        .arg(rota_model)
        .arg(data_path)
        .output()
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "minizinc could not be run"
        })?;
    Ok(Some(output))
}
