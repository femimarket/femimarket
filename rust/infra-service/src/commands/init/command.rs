pub async fn init(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    care_service::commands::init::command::init(database_url).await?;
    super::openapi::rust::rust().await?;
    super::openapi::kotlin::kotlin().await?;
    super::kotlin::kotlin().await
}
