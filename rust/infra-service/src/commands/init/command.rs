use std::path::Path;

pub async fn init(
    database_url: &str,
    matrix_url: &str,
    matrix_org: &str,
    matrix_root: &str,
    matrix_bots: &[String],
    matrix_tokens: &Path,
    matrix_admin_client_id: &Path,
    matrix_admin_client_secret: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    super::migration::migration(database_url).await?;
    super::matrix::bots::bots(matrix_url, matrix_org, matrix_bots, matrix_tokens, matrix_admin_client_id, matrix_admin_client_secret).await?;
    super::matrix::rooms::rooms(matrix_url, matrix_org, matrix_root, matrix_bots, matrix_tokens).await?;
    super::openapi::rust::rust().await?;
    super::openapi::kotlin::kotlin().await?;
    super::kotlin::kotlin().await
}
