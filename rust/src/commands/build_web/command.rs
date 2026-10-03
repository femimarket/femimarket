use super::*;
pub async fn command(root_dir: &std::path::Path) -> Result<(), &'static str> {
    let status = tokio::process::Command::new(root_dir.join("gradlew"))
        .current_dir(root_dir)
        .args([":app:webApp:wasmJsBrowserDistribution"])
        .status()
        .await
        .map_err(|error| {
            tracing::error!(% error, "gradlew");
            "gradlew could not be run"
        })?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| {
            tracing::error!(% status, "gradlew wasmJsBrowserDistribution");
            "gradlew wasmJsBrowserDistribution failed"
        })?;
    Ok(())
}
