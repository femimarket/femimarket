pub mod handle;
pub mod route;

#[derive(utoipa::ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct MusicExtractImage(pub Vec<u8>);
