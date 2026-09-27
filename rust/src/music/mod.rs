pub mod api;
pub mod harness;
pub mod projects;
pub mod style_prompts;
pub mod compositions;
pub mod lines;
pub mod themes;
pub mod faqs;
pub mod alignments;
pub mod videos;
pub mod extract_genre;
pub mod extract_image;
pub mod extract_lyrics;
pub mod list_asset;
pub mod list_asset_link;
pub mod list_line;
pub mod list_lyrics;
pub mod upload_image;
pub mod upload_song;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "music-service"),
    paths(
        crate::music::upload_song::route::upload_song,
        crate::music::upload_image::route::upload_image,
        crate::music::extract_genre::route::extract_genre,
        crate::music::extract_image::route::extract_image,
        crate::music::extract_lyrics::route::extract_lyrics,
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;
