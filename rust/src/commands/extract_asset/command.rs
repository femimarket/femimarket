use super::*;
pub async fn command(
    db_service: &impl DbService,
    media_dir: &str,
    asset_id: u64,
    extract_type: u8,
) -> Result<Vec<u8>, &'static str> {
    let song = match db_service.id::<AssetListFile>(asset_id).await? {
        Some(song) if song.kind == u16::from(KIND_ASSET_LIST_FILE) => song,
        _ => return Err("no file"),
    };
    let song_name_len = match song.name.iter().position(|byte| *byte == 0) {
        Some(len) => len,
        None => song.name.len(),
    };
    let song_name = std::str::from_utf8(&song.name[..song_name_len])
        .map_err(|_| "asset name is not utf-8")?;
    let tag = id3::Tag::read_from_path(std::path::Path::new(media_dir).join(song_name))
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "failed to read ID3 tag"
        })?;
    match extract_type {
        MusicExtractAssetDto::EXTRACT_TYPE_IMAGE => {
            match tag
                .pictures()
                .find(|picture| {
                    picture.picture_type == id3::frame::PictureType::CoverFront
                })
            {
                Some(picture) => Ok(picture.data.clone()),
                None => Err("no front-cover picture in this file"),
            }
        }
        MusicExtractAssetDto::EXTRACT_TYPE_GENRE => {
            match tag.genre_parsed() {
                Some(genre) => Ok(genre.into_owned().into_bytes()),
                None => Err("no genre to extract from this song"),
            }
        }
        MusicExtractAssetDto::EXTRACT_TYPE_LYRICS => {
            match tag.lyrics().next() {
                Some(lyrics) => Ok(lyrics.text.clone().into_bytes()),
                None => Err("no lyrics to extract from this song"),
            }
        }
        _ => Err("unknown extract type"),
    }
}
