#[derive(Clone, Debug, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct Line {
    pub id: i32,
    pub composition_id: i32,
    pub sort: String,
    pub text: String,
    pub start_ms: f64,
    pub context: Option<String>,
    pub goal: Option<String>,
}
