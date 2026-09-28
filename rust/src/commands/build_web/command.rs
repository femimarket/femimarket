use super::*;
pub async fn command(
    root_dir: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let status = tokio::process::Command::new(root_dir.join("gradlew"))
        .current_dir(root_dir)
        .args([":app:webApp:wasmJsBrowserDistribution"])
        .status()
        .await?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("gradlew wasmJsBrowserDistribution: {status}"))?;
    Ok(())
}
