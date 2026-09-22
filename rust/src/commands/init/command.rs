pub async fn init(root_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    tokio::try_join!(super::openapi::rust::rust(root_dir), async {
        super::openapi::kotlin::kotlin(root_dir).await?;
        super::kotlin::kotlin(root_dir).await
    })?;
    Ok(())
}
