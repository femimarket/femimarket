pub mod api;
pub mod harness;
pub mod assets;
pub mod asset_links;
pub mod projects;
pub mod style_prompts;
pub mod compositions;
pub mod lines;
pub mod themes;
pub mod faqs;
pub mod alignments;
pub mod videos;
pub mod lyrics;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "music-service"),
    paths(
        crate::music::assets::create::route::create,
        crate::music::assets::song::upload::route::upload,
        crate::music::assets::song::extract_image::route::extract_image,
        crate::music::assets::song::extract_lyrics::route::extract_lyrics,
        crate::music::assets::song::extract_genre::route::extract_genre,
        crate::music::assets::upload_image::route::upload_image,
        crate::music::lyrics::create::route::create,
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;
