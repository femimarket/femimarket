use crate::db_service::DbService;

use crate::music::assets::Asset;
use crate::commands::serve::AppState;

pub(crate) async fn extract_image(state: &AppState, id: u64) -> Result<Option<id3::frame::Picture>, Box<dyn std::error::Error + Send + Sync>> {
    match state.database.music_list_asset().id::<Asset>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(song) => Ok(id3::no_tag_ok(id3::Tag::read_from_path(
            std::path::Path::new(&state.fs_url).join(std::str::from_utf8(&song.name)?.trim_end_matches('\0')),
        ))?
        .and_then(|tag| tag.pictures().find(|picture| picture.picture_type == id3::frame::PictureType::CoverFront).cloned())),
        None => Ok(None),
    }
}
