use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware::Next;
use axum::response::Response;
use axum::Router;
use matrix_sdk::authentication::matrix::MatrixSession;
use matrix_sdk::authentication::SessionTokens;
use matrix_sdk::config::SyncSettings;
use matrix_sdk::ruma::events::room::member::StrippedRoomMemberEvent;
use matrix_sdk::ruma::events::room::message::{OriginalSyncRoomMessageEvent, Relation};
use matrix_sdk::ruma::{OwnedDeviceId, OwnedRoomAliasId, OwnedRoomId, OwnedUserId};
use matrix_sdk::{Client, Room, RoomState, SessionMeta};
use mysql_async::Pool;
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let ip = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("?")
        .to_string();
    let host = request
        .headers()
        .get("x-forwarded-host")
        .or_else(|| request.headers().get(axum::http::header::HOST))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(':').next())
        .map(str::trim)
        .unwrap_or("?")
        .to_string();

    let start = Instant::now();
    let response = next.run(request).await;
    let duration_ms = start.elapsed().as_millis();
    let status = response.status();

    match status.is_client_error() || status.is_server_error() {
        true => {
            let (parts, body) = response.into_parts();
            let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap_or_default();
            let error = String::from_utf8_lossy(&bytes);
            match status.is_server_error() {
                true => tracing::event!(
                    tracing::Level::ERROR,
                    path = %uri, host = %host, method = %method,
                    status = status.as_u16(), duration_ms, ip = %ip,
                    error = %error,
                ),
                false => tracing::event!(
                    tracing::Level::WARN,
                    path = %uri, host = %host, method = %method,
                    status = status.as_u16(), duration_ms, ip = %ip,
                    error = %error,
                ),
            }
            Response::from_parts(parts, axum::body::Body::from(bytes))
        }
        false => {
            tracing::event!(
                tracing::Level::INFO,
                path = %uri, host = %host, method = %method,
                status = status.as_u16(), duration_ms, ip = %ip,
            );
            response
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool,
    pub client: Client,
    pub room_id: OwnedRoomId,
}

#[derive(serde::Deserialize)]
struct WhoAmI {
    device_id: OwnedDeviceId,
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    crate::threads::get::post_id::route::post_id,
    crate::threads::get::event_id::route::event_id,
    crate::threads::post::thread::route::thread,
    crate::threads::post::reply::route::reply,
))]
pub struct ApiDoc;

pub async fn serve(
    database_url: &str,
    matrix_url: &str,
    matrix_org: &str,
    matrix_root: &str,
    matrix_tokens: &std::path::Path,
    user_url: &str,
    chat_url: &str,
    password: &str,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let pool = Pool::new(
        mysql_async::OptsBuilder::from_opts(mysql_async::Opts::from_url(database_url)?)
            .setup(vec!["SET time_zone = '+00:00'"]),
    );
    let bot_id = OwnedUserId::try_from(format!("@{matrix_root}bot:{matrix_org}"))?;
    let access_token = std::fs::read_to_string(matrix_tokens.join(bot_id.as_str()))?;
    let whoami: WhoAmI = reqwest::Client::new()
        .get(format!("{matrix_url}/_matrix/client/v3/account/whoami"))
        .bearer_auth(access_token.trim())
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let client = Client::builder().homeserver_url(matrix_url).build().await?;
    client
        .restore_session(MatrixSession {
            meta: SessionMeta { user_id: bot_id.clone(), device_id: whoami.device_id },
            tokens: SessionTokens { access_token: access_token.trim().to_string(), refresh_token: None },
        })
        .await?;
    let room_id: OwnedRoomId = client.resolve_room_alias(&OwnedRoomAliasId::try_from(format!("#{matrix_root}:{matrix_org}"))?).await?.room_id;
    client.add_event_handler(|event: StrippedRoomMemberEvent, client: Client, room: Room| async move {
        if room.state() == RoomState::Invited && client.user_id() == Some(&*event.state_key) {
            room.join().await?;
        }
        Ok::<_, matrix_sdk::Error>(())
    });
    let user_configuration = user_client::apis::configuration::Configuration {
        base_path: user_url.to_string(),
        bearer_access_token: Some(password.to_string()),
        ..Default::default()
    };
    let chat_configuration = chat_client::apis::configuration::Configuration {
        base_path: chat_url.to_string(),
        bearer_access_token: Some(password.to_string()),
        ..Default::default()
    };
    client.add_event_handler({
        let pool = pool.clone();
        let room_id = room_id.clone();
        move |event: OriginalSyncRoomMessageEvent, room: Room| {
            let pool = pool.clone();
            let room_id = room_id.clone();
            let bot_id = bot_id.clone();
            let user_configuration = user_configuration.clone();
            let chat_configuration = chat_configuration.clone();
            async move {
                if room.room_id() != room_id || event.sender == bot_id {
                    return Ok(());
                }
                let Some(Relation::Thread(thread)) = &event.content.relates_to else { return Ok(()) };
                let Some(found) = crate::threads::get::event_id::handle::event_id(&pool, thread.event_id.as_str()).await? else {
                    return Ok(());
                };
                let user = user_client::apis::users_api::matrix_id(&user_configuration, event.sender.as_str()).await?;
                tracing::info!("reply from {} on post {}", user.id, found.post_id);
                chat_client::apis::replies_api::reply(
                    &chat_configuration,
                    chat_client::models::ReplyPostReply { post_id: found.post_id, body: event.content.body().to_string() },
                )
                .await?;
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
            }
        }
    });
    let app = Router::new()
        .merge(crate::threads::route::route())
        .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(axum::middleware::from_fn(log_requests))
        .with_state(AppState { pool, client: client.clone(), room_id });
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    tokio::select! {
        served = std::future::IntoFuture::into_future(axum::serve(listener, app)) => served?,
        synced = client.sync(SyncSettings::default()) => synced?,
    }
    Ok(())
}
