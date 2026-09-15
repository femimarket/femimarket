use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, ClientId, DeviceAuthorizationUrl, RefreshToken, Scope, StandardDeviceAuthorizationResponse, TokenResponse,
    TokenUrl,
};
use reqwest::{StatusCode, Url};
use std::path::Path;

use super::Auth;

pub async fn auth(matrix_url: &str, auth_dir: &Path, client_uri: Url) -> Result<Auth, Box<dyn std::error::Error>> {
    let http = reqwest::ClientBuilder::new().redirect(reqwest::redirect::Policy::none()).build()?;
    let metadata = http
        .get(format!("{matrix_url}/_matrix/client/v1/auth_metadata"))
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;
    let auth_url = AuthUrl::new(
        metadata["authorization_endpoint"].as_str().ok_or("auth_metadata missing authorization_endpoint")?.to_string(),
    )?;
    let token_url =
        TokenUrl::new(metadata["token_endpoint"].as_str().ok_or("auth_metadata missing token_endpoint")?.to_string())?;
    let device_authorization_url = DeviceAuthorizationUrl::new(
        metadata["device_authorization_endpoint"]
            .as_str()
            .ok_or("auth_metadata missing device_authorization_endpoint")?
            .to_string(),
    )?;
    let whoami_url = format!("{matrix_url}/_matrix/client/v3/account/whoami");
    let path = auth_dir.join("auth.json");
    let auth = match std::fs::read(&path) {
        Ok(bytes) => {
            let saved: Auth = serde_json::from_slice(&bytes)?;
            let whoami = http.get(&whoami_url).bearer_auth(&saved.access_token).send().await?;
            match whoami.status() {
                StatusCode::UNAUTHORIZED => {
                    let token = BasicClient::new(ClientId::new(saved.client_id.clone()))
                        .set_auth_uri(auth_url)
                        .set_token_uri(token_url)
                        .set_device_authorization_url(device_authorization_url)
                        .exchange_refresh_token(&RefreshToken::new(saved.refresh_token.clone()))
                        .request_async(&http)
                        .await?;
                    Auth {
                        client_id: saved.client_id,
                        access_token: token.access_token().secret().clone(),
                        refresh_token: token.refresh_token().map(|token| token.secret().clone()).unwrap_or(saved.refresh_token),
                    }
                }
                _ => {
                    whoami.error_for_status()?;
                    saved
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let registration = http
                .post(metadata["registration_endpoint"].as_str().ok_or("auth_metadata missing registration_endpoint")?)
                .json(&serde_json::json!({
                    "client_name": "femi",
                    "client_uri": client_uri,
                    "application_type": "native",
                    "token_endpoint_auth_method": "none",
                    "grant_types": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token"],
                    "response_types": [],
                }))
                .send()
                .await?
                .error_for_status()?
                .json::<serde_json::Value>()
                .await?;
            let client_id = registration["client_id"].as_str().ok_or("registration response missing client_id")?.to_string();
            let client = BasicClient::new(ClientId::new(client_id.clone()))
                .set_auth_uri(auth_url)
                .set_token_uri(token_url)
                .set_device_authorization_url(device_authorization_url);
            let details: StandardDeviceAuthorizationResponse = client
                .exchange_device_code()
                .add_scope(Scope::new("urn:matrix:client:api:*".to_string()))
                .add_scope(Scope::new(format!("urn:matrix:client:device:{}", uuid::Uuid::new_v4().simple())))
                .request_async(&http)
                .await?;
            println!(
                "{}",
                details
                    .verification_uri_complete()
                    .map(|uri| uri.secret().to_string())
                    .unwrap_or_else(|| details.verification_uri().to_string())
            );
            println!("{}", details.user_code().secret());
            let token = client.exchange_device_access_token(&details).request_async(&http, tokio::time::sleep, None).await?;
            Auth {
                client_id,
                access_token: token.access_token().secret().clone(),
                refresh_token: token.refresh_token().ok_or("token response missing refresh_token")?.secret().clone(),
            }
        }
        Err(error) => return Err(error.into()),
    };
    let whoami = http
        .get(&whoami_url)
        .bearer_auth(&auth.access_token)
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;
    tracing::info!(user_id = whoami["user_id"].as_str().ok_or("whoami response missing user_id")?);
    std::fs::create_dir_all(auth_dir)?;
    std::fs::write(&path, serde_json::to_vec_pretty(&auth)?)?;
    Ok(auth)
}
