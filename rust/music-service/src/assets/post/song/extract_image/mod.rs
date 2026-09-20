pub mod handle;
pub mod route;

#[derive(utoipa::ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct AssetPostSongExtractImage(pub Vec<u8>);
