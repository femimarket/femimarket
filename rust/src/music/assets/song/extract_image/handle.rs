use crate::db_service::DbService;

use crate::music::assets::Asset;
use crate::commands::serve::AppState;

pub(crate) async fn extract_image(state: &AppState, id: i64) -> Result<Option<id3::frame::Picture>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(state
        .db_service
        .id::<Asset>(id)
        .await?
        .map(|song| id3::no_tag_ok(id3::Tag::read_from_path(std::path::Path::new(&state.fs_url).join(&song.name))))
        .transpose()?
        .flatten()
        .and_then(|tag| tag.pictures().find(|picture| picture.picture_type == id3::frame::PictureType::CoverFront).cloned()))
}
