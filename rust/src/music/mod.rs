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
        crate::music::list_asset::route::list_asset,
        crate::music::list_asset::route::post_list_asset,
        crate::music::list_asset::route::put_list_asset,
        crate::music::list_asset::route::patch_list_asset_user_id,
        crate::music::list_asset::route::patch_list_asset_asset_type,
        crate::music::list_asset::route::patch_list_asset_name,
        crate::music::list_asset_link::route::list_asset_link,
        crate::music::list_asset_link::route::post_list_asset_link,
        crate::music::list_asset_link::route::put_list_asset_link,
        crate::music::list_asset_link::route::patch_list_asset_link_a_id,
        crate::music::list_asset_link::route::patch_list_asset_link_b_id,
        crate::music::list_line::route::list_line,
        crate::music::list_line::route::post_list_line,
        crate::music::list_line::route::put_list_line,
        crate::music::list_line::route::patch_list_line_lyrics_id,
        crate::music::list_line::route::patch_list_line_text,
        crate::music::list_lyrics::route::list_lyrics,
        crate::music::list_lyrics::route::post_list_lyrics,
        crate::music::list_lyrics::route::put_list_lyrics,
        crate::music::list_lyrics::route::patch_list_lyrics_asset_id,
        crate::music::list_lyrics::route::patch_list_lyrics_lyrics_id,
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;
