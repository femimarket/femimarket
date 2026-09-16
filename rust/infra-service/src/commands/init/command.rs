pub async fn init(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    tokio::try_join!(super::migration::migration(database_url), super::openapi::rust::rust(), async {
        super::openapi::kotlin::kotlin().await?;
        super::kotlin::kotlin().await
    })?;
    Ok(())
}
