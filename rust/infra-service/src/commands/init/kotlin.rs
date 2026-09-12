pub async fn kotlin() -> Result<(), Box<dyn std::error::Error>> {
    let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let status = tokio::process::Command::new(format!("{root}/gradlew"))
        .current_dir(&root)
        .args([":app:webApp:wasmJsBrowserDistribution"])
        .status()
        .await?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("gradlew wasmJsBrowserDistribution: {status}"))?;
    Ok(())
}
