use std::path::Path;

use reqwest::StatusCode;
use serde_json::json;

pub async fn rooms(
    matrix_url: &str,
    matrix_org: &str,
    matrix_root: &str,
    matrix_bots: &[String],
    matrix_tokens: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let http = reqwest::Client::new();
    for bot in matrix_bots {
        let token = std::fs::read_to_string(matrix_tokens.join(format!("@{bot}bot:{matrix_org}")))?;
        let alias = format!("#{bot}:{matrix_org}");
        let mut directory = reqwest::Url::parse(matrix_url)?;
        directory
            .path_segments_mut()
            .map_err(|()| format!("{matrix_url} cannot be a base url"))?
            .extend(["_matrix", "client", "v3", "directory", "room", alias.as_str()]);
        let found = http.get(directory).bearer_auth(token.trim()).send().await?;
        match found.status() {
            StatusCode::NOT_FOUND => {
                http.post(format!("{matrix_url}/_matrix/client/v3/createRoom"))
                    .bearer_auth(token.trim())
                    .json(&json!({
                        "room_alias_name": bot,
                        "preset": "trusted_private_chat",
                        "invite": [format!("@{matrix_root}:{matrix_org}")],
                    }))
                    .send()
                    .await?
                    .error_for_status()?;
            }
            _ => {
                found.error_for_status()?;
            }
        }
        println!("{alias} ready");
    }
    Ok(())
}
