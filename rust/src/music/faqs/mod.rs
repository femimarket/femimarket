#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Faq {
    pub id: i32,
    pub audio_id: i32,
    pub question: String,
    pub answer: Option<String>,
}
