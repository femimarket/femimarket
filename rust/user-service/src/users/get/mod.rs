pub mod candidates;
pub mod companies;
pub mod id;
pub mod list;
pub mod matrix_id;
pub mod me;
pub mod route;
pub mod service_users;
pub mod staffs;

#[derive(serde::Deserialize, utoipa::IntoParams)]
pub struct UserGetQuery {
    pub id: Option<String>,
}
