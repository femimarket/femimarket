use crate::db_service::DbService;
use crate::id_service::IdService;
use tokio::io::AsyncRead;

use crate::music::assets::{Asset, AssetType};
use crate::commands::serve::AppState;

pub(crate) async fn upload_image(
    state: &AppState,
    id_service: &mut impl IdService,
    user_id: i64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Option<Asset>, Box<dyn std::error::Error + Send + Sync>> {
    if !state.db_service.filter1::<Asset, String>("name", name.clone()).await?.is_empty() {
        return Ok(None);
    }

    let mut file = tokio::fs::File::create(std::path::Path::new(&state.fs_url).join(&name)).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let id = id_service.next_id().await?;
    let asset = state
        .db_service
        .create_with_id::<Asset>(serde_json::json!({ "id": id, "user_id": user_id, "name": name, "asset_type": AssetType::FrontCover }))
        .await?;
    id_service.commit_id().await?;
    Ok(Some(asset))
}
