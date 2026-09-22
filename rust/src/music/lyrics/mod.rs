pub mod create;
pub mod route;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Lyrics {
    pub id: i64,
    pub lyrics: String,
}
