use db_service::DbService;
use id_service::surreal::SurrealIdService;
use id_service::IdService;
use tokio::io::AsyncRead;

use crate::assets::{Asset, AssetType};
use crate::commands::serve::AppState;

pub(crate) async fn image(
    state: &AppState,
    user_id: i64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Option<Asset>, Box<dyn std::error::Error + Send + Sync>> {
    if !state.db_service.filter1::<Asset, String>("assets", "name", name.clone()).await?.is_empty() {
        return Ok(None);
    }

    let mut file = tokio::fs::File::create(std::path::Path::new(&state.fs_url).join(&name)).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let mut id_service = SurrealIdService::new(state.db.clone(), state.lock.clone());
    let asset = state
        .db_service
        .create_with_id("assets", Asset { id: id_service.next_id("assets").await?, user_id, name, asset_type: AssetType::FrontCover })
        .await?;
    id_service.commit_id().await?;
    Ok(Some(asset))
}
