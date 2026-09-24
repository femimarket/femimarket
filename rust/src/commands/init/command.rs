pub async fn init(root_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    super::kotlin::kotlin(root_dir).await?;
    Ok(())
}
