#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct StylePrompt {
    pub id: i32,
    pub song_id: i32,
    pub text: String,
}
