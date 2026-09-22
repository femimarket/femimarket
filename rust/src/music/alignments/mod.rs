#[derive(Clone, Debug, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct Alignment {
    pub id: i32,
    pub audio_id: i32,
    pub text: String,
    pub start: f64,
    pub end: f64,
}
