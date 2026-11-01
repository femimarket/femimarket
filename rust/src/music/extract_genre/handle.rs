// use crate::db_service::DbService;
// use id3::TagLike;

// use crate::commands::serve::AppState;
// use crate::music::list_asset::MusicListAsset;

// pub(crate) async fn extract_genre(state: &AppState, id: u64) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
//     match state.database.id::<MusicListAsset>(id).await.map_err(|error| format!("{error:?}"))? {
//         Some(song) => Ok(id3::no_tag_ok(id3::Tag::read_from_path(
//             std::path::Path::new(&state.media_dir).join(std::str::from_utf8(&song.name)?.trim_end_matches('\0')),
//         ))?
//         .and_then(|tag| tag.genre_parsed().map(|genre| genre.into_owned()))),
//         None => Ok(None),
//     }
// }
