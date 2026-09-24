pub mod handle;
pub mod route;

#[derive(utoipa::ToSchema)]
pub struct MusicCreateAsset {
    #[schema(value_type = String, format = Binary)]
    #[allow(dead_code)]
    pub file: String,
}
