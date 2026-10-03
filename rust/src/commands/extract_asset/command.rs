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
    let mut file_name_bytes = [0u8; 24];
    let file_name = song.file_name(&mut file_name_bytes)?;
    let tag = id3::Tag::read_from_path(std::path::Path::new(media_dir).join(file_name))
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
            match (tag.synchronised_lyrics().next(), tag.lyrics().next()) {
                (Some(synchronised_lyrics), _) => {
                    let lines = synchronised_lyrics
                        .content
                        .chunk_by(|(_, text), _| {
                            !(text.contains('\n') && text.trim().is_empty())
                        })
                        .map(|line| {
                            line.iter()
                                .enumerate()
                                .filter(|(_, (_, text))| !text.trim().is_empty())
                                .map(|(index, (start, text))| {
                                    let end = match line.get(index + 1) {
                                        Some((next, _)) => *next,
                                        None => start + MusicExtractAssetDto::LAST_END_MS,
                                    };
                                    format!(
                                        "{start}{part}{end}{part}{text}", part =
                                        char::from(MusicExtractAssetDto::SEPARATOR_PART)
                                    )
                                        .into_bytes()
                                })
                                .collect::<Vec<_>>()
                                .join(&[MusicExtractAssetDto::SEPARATOR_WORD][..])
                        })
                        .filter(|line| !line.is_empty())
                        .collect::<Vec<_>>()
                        .join(&[MusicExtractAssetDto::SEPARATOR_LINE][..]);
                    Ok([&[MusicExtractAssetDto::HEADER_SYLT][..], &lines[..]].concat())
                }
                (None, Some(lyrics)) => {
                    Ok(
                        [
                            &[MusicExtractAssetDto::HEADER_USLT][..],
                            lyrics.text.as_bytes(),
                        ]
                            .concat(),
                    )
                }
                (None, None) => Err("no lyrics to extract from this song"),
            }
        }
        _ => Err("unknown extract type"),
    }
}
