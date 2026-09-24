pub mod handle;
pub mod route;

#[derive(utoipa::ToSchema)]
pub struct MusicUploadImage {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}
