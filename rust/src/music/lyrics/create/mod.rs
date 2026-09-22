pub mod handle;
pub mod route;

#[derive(serde::Deserialize, utoipa::ToSchema)]
pub struct LyricsCreate {
    pub lyrics: String,
}
