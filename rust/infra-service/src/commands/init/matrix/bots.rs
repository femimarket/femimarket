use std::path::Path;

use reqwest::StatusCode;
use serde_json::{Value, json};

pub async fn bots(
    matrix_url: &str,
    matrix_org: &str,
    matrix_bots: &[String],
    matrix_tokens: &Path,
    matrix_admin_client_id: &Path,
    matrix_admin_client_secret: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let http = reqwest::Client::new();
    let metadata = http
        .get(format!("{matrix_url}/_matrix/client/v1/auth_metadata"))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    let issuer = metadata["issuer"].as_str().ok_or("auth_metadata missing issuer")?.trim_end_matches('/');
    let token_endpoint = metadata["token_endpoint"].as_str().ok_or("auth_metadata missing token_endpoint")?;
    let client_id = std::fs::read_to_string(matrix_admin_client_id)?;
    let client_secret = std::fs::read_to_string(matrix_admin_client_secret)?;
    let admin = http
        .post(token_endpoint)
        .form(&[
            ("grant_type", "client_credentials"),
            ("scope", "urn:mas:admin"),
            ("client_id", client_id.trim()),
            ("client_secret", client_secret.trim()),
        ])
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    let admin = admin["access_token"].as_str().ok_or("token response missing access_token")?;
    std::fs::create_dir_all(matrix_tokens)?;
    for bot in matrix_bots {
        let user_id = format!("@{bot}bot:{matrix_org}");
        let user = http.get(format!("{issuer}/api/admin/v1/users/by-username/{bot}bot")).bearer_auth(admin).send().await?;
        let user = match user.status() {
            StatusCode::NOT_FOUND => http
                .post(format!("{issuer}/api/admin/v1/users"))
                .bearer_auth(admin)
                .json(&json!({ "username": format!("{bot}bot") }))
                .send()
                .await?
                .error_for_status()?
                .json::<Value>()
                .await?,
            _ => user.error_for_status()?.json::<Value>().await?,
        };
        let token = matrix_tokens.join(&user_id);
        if !token.exists() {
            let session = http
                .post(format!("{issuer}/api/admin/v1/personal-sessions"))
                .bearer_auth(admin)
                .json(&json!({
                    "actor_user_id": user["data"]["id"].as_str().ok_or("user response missing data.id")?,
                    "human_name": user_id,
                    "scope": format!("urn:matrix:client:api:* urn:matrix:client:device:{}", uuid::Uuid::new_v4().simple()),
                }))
                .send()
                .await?
                .error_for_status()?
                .json::<Value>()
                .await?;
            std::fs::write(
                &token,
                session["data"]["attributes"]["access_token"]
                    .as_str()
                    .ok_or("personal session response missing data.attributes.access_token")?,
            )?;
        }
        println!("{user_id} ready");
    }
    Ok(())
}
