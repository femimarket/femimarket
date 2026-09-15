pub async fn init(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    super::migration::migration(database_url).await?;
    super::openapi::rust::rust().await?;
    super::openapi::kotlin::kotlin().await?;
    super::kotlin::kotlin().await
}
