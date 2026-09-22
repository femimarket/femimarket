use crate::db_service::DbService;
use crate::id_service::IdService;
use id3::frame::PictureType;
use id3::Tag;
use tokio::io::AsyncRead;

use crate::music::asset_links::AssetLink;
use crate::music::assets::{Asset, AssetType};
use crate::commands::serve::AppState;

// bytes go straight to disk, never held whole in ram. rows come last: a row
// pointing at a file that never finished is the failure mode to avoid.
// the medium is sniffed from the stored bytes (extensions lie), then each
// medium runs its own arm: audio reads its id3 back — a front-cover picture
// becomes its own asset row, connected through asset_links. what a connection
// means is already said by each side's asset_type — the link itself stays dumb.
pub(crate) async fn create(
    state: &AppState,
    id_service: &mut impl IdService,
    user_id: i64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Option<Asset>, Box<dyn std::error::Error + Send + Sync>> {
    if !state.db_service.filter1::<Asset, String>("name", name.clone()).await?.is_empty() {
        return Ok(None);
    }

    let path = std::path::Path::new(&state.fs_url).join(&name);
    let mut file = tokio::fs::File::create(&path).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let id = id_service.next_id().await?;
    let asset = state
        .db_service
        .create_with_id::<Asset>(serde_json::json!({ "id": id, "user_id": user_id, "name": name, "asset_type": AssetType::Song }))
        .await?;
    id_service.commit_id().await?;

    if let Ok(tag) = Tag::read_from_path(&path) {
        if let Some(picture) = tag.pictures().find(|p| p.picture_type == PictureType::CoverFront) {
            if let Some(kind) = infer::get(&picture.data) {
                let cover_name = format!("{name}-front_cover.{}", kind.extension());
                if state.db_service.filter1::<Asset, String>("name", cover_name.clone()).await?.is_empty() {
                    tokio::fs::write(std::path::Path::new(&state.fs_url).join(&cover_name), &picture.data).await?;
                    let cover_id = id_service.next_id().await?;
                    let cover = state
                        .db_service
                        .create_with_id::<Asset>(serde_json::json!({ "id": cover_id, "user_id": user_id, "name": cover_name, "asset_type": AssetType::FrontCover }))
                        .await?;
                    id_service.commit_id().await?;
                    let link_id = id_service.next_id().await?;
                    state
                        .db_service
                        .create_with_id::<AssetLink>(serde_json::json!({ "id": link_id, "a_id": asset.id, "b_id": cover.id }))
                        .await?;
                    id_service.commit_id().await?;
                }
            }
        }
    }

    Ok(Some(asset))
}
