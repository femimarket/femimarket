#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Project {
    pub id: i32,
    pub user_id: i32,
    pub name: String,
}
