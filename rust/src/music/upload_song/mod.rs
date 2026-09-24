pub mod handle;
pub mod route;

#[derive(utoipa::ToSchema)]
pub struct MusicUploadSong {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}
