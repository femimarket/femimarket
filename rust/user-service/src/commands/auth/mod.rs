pub mod command;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Auth {
    pub client_id: String,
    pub access_token: String,
    pub refresh_token: String,
}
