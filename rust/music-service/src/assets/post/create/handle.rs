use db_service::DbService;
use id3::frame::PictureType;
use id3::Tag;
use id_service::surreal::SurrealIdService;
use id_service::IdService;
use tokio::io::{AsyncRead, AsyncReadExt};

use crate::asset_links::AssetLink;
use crate::assets::{Asset, AssetType};
use crate::commands::serve::AppState;

// bytes go straight to disk, never held whole in ram. rows come last: a row
// pointing at a file that never finished is the failure mode to avoid.
// the medium is sniffed from the stored bytes (extensions lie), then each
// medium runs its own arm: audio reads its id3 back — a front-cover picture
// becomes its own asset row, connected through asset_links. what a connection
// means is already said by each side's asset_type — the link itself stays dumb.
pub(crate) async fn create(
    state: &AppState,
    user_id: i64,
    name: String,
    mut reader: impl AsyncRead + Unpin,
) -> Result<Asset, Box<dyn std::error::Error + Send + Sync>> {
    if !state.db_service.filter1::<Asset, String>("assets", "name", name.clone()).await?.is_empty() {
        return Err(format!("asset '{name}' already exists").into());
    }

    let path = std::path::Path::new(&state.fs_url).join(&name);
    let mut file = tokio::fs::File::create(&path).await?;
    tokio::io::copy(&mut reader, &mut file).await?;

    let mut head = vec![0u8; 8192];
    let read = tokio::fs::File::open(&path).await?.read(&mut head).await?;
    let kind = infer::get(&head[..read]).ok_or_else(|| format!("could not sniff the type of '{name}'"))?;

    match kind.matcher_type() {
        infer::MatcherType::Audio => {
            let mut id_service = SurrealIdService::new(state.db.clone(), state.lock.clone());
            let id = id_service.next_id("assets").await?;
            let asset = state
                .db_service
                .create_with_id("assets", Asset { id, user_id, name: name.clone(), asset_type: AssetType::Song })
                .await?;
            id_service.commit_id().await?;

            if let Ok(tag) = Tag::read_from_path(&path) {
                if let Some(picture) = tag.pictures().find(|p| p.picture_type == PictureType::CoverFront) {
                    if let Some(kind) = infer::get(&picture.data) {
                        let cover_name = format!("{name}-front_cover.{}", kind.extension());
                        if state.db_service.filter1::<Asset, String>("assets", "name", cover_name.clone()).await?.is_empty() {
                            tokio::fs::write(std::path::Path::new(&state.fs_url).join(&cover_name), &picture.data).await?;
                            let mut cover_id_service = SurrealIdService::new(state.db.clone(), state.lock.clone());
                            let cover_id = cover_id_service.next_id("assets").await?;
                            state
                                .db_service
                                .create_with_id("assets", Asset { id: cover_id, user_id, name: cover_name, asset_type: AssetType::FrontCover })
                                .await?;
                            cover_id_service.commit_id().await?;
                            let mut link_id_service = SurrealIdService::new(state.db.clone(), state.lock.clone());
                            let link_id = link_id_service.next_id("asset_links").await?;
                            state
                                .db_service
                                .create_with_id("asset_links", AssetLink { id: link_id, a_id: id, b_id: cover_id })
                                .await?;
                            link_id_service.commit_id().await?;
                        }
                    }
                }
            }

            Ok(asset)
        }
        infer::MatcherType::Image => unimplemented!("image assets"),
        infer::MatcherType::Video => unimplemented!("video assets"),
        other => Err(format!("'{name}' is {other:?}, not a supported medium").into()),
    }
}
