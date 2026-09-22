#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct Theme {
    pub id: i32,
    pub line_id: i32,
    pub theme: String,
    // the base of ideas grown from the theme, then the scene written from it
    pub expand: Option<String>,
    pub scene: Option<String>,
}
