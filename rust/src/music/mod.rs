pub mod api;
pub mod harness;
pub mod asset_links;
pub mod projects;
pub mod style_prompts;
pub mod compositions;
pub mod lines;
pub mod themes;
pub mod faqs;
pub mod alignments;
pub mod videos;
pub mod create_asset_link;
pub mod create_lyrics;
pub mod extract_genre;
pub mod extract_image;
pub mod extract_lyrics;
pub mod list_asset;
pub mod list_asset_link;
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
        crate::music::create_asset_link::route::create_asset_link,
        crate::music::create_lyrics::route::create_lyrics,
        crate::music::extract_genre::route::extract_genre,
        crate::music::extract_image::route::extract_image,
        crate::music::extract_lyrics::route::extract_lyrics,
        crate::music::list_asset::route::list_asset,
        crate::music::list_asset_link::route::list_asset_link,
        crate::music::list_lyrics::route::list_lyrics,
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;
