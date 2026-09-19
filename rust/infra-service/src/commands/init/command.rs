pub async fn init() -> Result<(), Box<dyn std::error::Error>> {
    tokio::try_join!(super::openapi::rust::rust(), async {
        super::openapi::kotlin::kotlin().await?;
        super::kotlin::kotlin().await
    })?;
    Ok(())
}
