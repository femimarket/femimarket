#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Composition {
    pub id: i32,
    pub song_id: i32,
    pub name: String,
}
