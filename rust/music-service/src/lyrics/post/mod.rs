pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct LyricsPost {
    pub lyrics: String,
}
