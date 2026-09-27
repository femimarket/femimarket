pub mod command;
pub mod couch;
pub mod frpc;
pub mod phpfm;
pub mod spring;
pub mod web;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::OnceLock;
use std::time::Instant;
use axum::http::{HeaderName, HeaderValue};
use axum::Router;
use tokio::io::AsyncBufReadExt;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, OriginalUri};
use axum::http::header::{CONNECTION, CONTENT_LENGTH, HOST, TRANSFER_ENCODING};
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::routing::{get, post};
use tower_http::cors::{Any, CorsLayer};
use owo_colors::{AnsiColors, OwoColorize};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tower::ServiceExt;
#[derive(Clone)]
pub struct AppState {
    pub database: std::sync::Arc<crate::file::FileDbService>,
    pub geo_database_url: String,
    pub motis_url: String,
    pub fs_url: String,
    pub weight_solver_max_seconds: i32,
    pub weight_solver_workers: i32,
}
pub static ALIBABA_STUDIO_API_LOCK: OnceLock<String> = OnceLock::new();
pub static ALIBABA_STUDIO_BASE_LOCK: OnceLock<String> = OnceLock::new();
pub static FAL_KEY_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_KEY_LOCK: OnceLock<String> = OnceLock::new();
pub static NGROK_AI_LOCK: OnceLock<String> = OnceLock::new();
pub static NGROK_AI_URL_LOCK: OnceLock<String> = OnceLock::new();
pub static QWEN_ASR_0_6B_DIR_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_LTX2_3A2V_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static SSLPUB_LOCK: OnceLock<String> = OnceLock::new();
pub static SSLPRIV_LOCK: OnceLock<String> = OnceLock::new();
#[derive(serde::Deserialize)]
pub struct Service {
    #[serde(skip)]
    pub host: Option<String>,
    pub run: Option<String>,
    pub path: Option<String>,
    pub addr: Option<String>,
    pub ssldir: Option<std::path::PathBuf>,
    pub color: Option<String>,
    #[serde(default)]
    pub strip_prefix: bool,
}
pub async fn command(
    database: crate::file::FileDbService,
    motis_url: &str,
    ui_database_url: &str,
    localisation_database_url: &str,
    geo_database_url: &str,
    user_url: &str,
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
    wp_dir: &std::path::Path,
    php_fpm: &str,
    pg_dir: &std::path::Path,
    frpc_dir: &std::path::Path,
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let services = std::env::vars()
        .filter(|(name, _)| name.starts_with("SERVICE_"))
        .map(|(name, value)| {
            let host = name["SERVICE_".len()..].to_ascii_lowercase().replace('_', ".");
            let service: Service = serde_path_to_error::deserialize(
                    &mut serde_json::Deserializer::from_str(&value),
                )
                .map_err(|error| format!("{host}: {error}"))?;
            Ok::<
                _,
                Box<dyn std::error::Error>,
            >(Service {
                host: Some(host),
                addr: service
                    .addr
                    .map(|addr| match addr.contains("://") {
                        true => addr,
                        false => format!("http://{addr}"),
                    }),
                ..service
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let width = services
        .iter()
        .filter_map(|service| service.host.as_deref())
        .map(str::len)
        .max()
        .ok_or("no SERVICE_ variable set")?;
    let provider = rustls::crypto::ring::default_provider();
    let mut resolver = rustls::server::ResolvesServerCertUsingSni::new();
    for service in &services {
        let (Some(host), Some(dir)) = (&service.host, &service.ssldir) else { continue };
        for served in [host.clone(), format!("www.{host}")] {
            let cert_file = dir.join(format!("{served}.crt"));
            let key_file = dir.join(format!("{served}.key"));
            let chain = CertificateDer::pem_file_iter(&cert_file)
                .map_err(|error| format!("{}: {error}", cert_file.display()))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("{}: {error}", cert_file.display()))?;
            let key = PrivateKeyDer::from_pem_file(&key_file)
                .map_err(|error| format!("{}: {error}", key_file.display()))?;
            resolver
                .add(
                    &served,
                    rustls::sign::CertifiedKey::from_der(chain, key, &provider)?,
                )
                .map_err(|error| format!("{served}: {error}"))?;
            tracing::info!("{served} certificate from {}", cert_file.display());
        }
    }
    let childs = services
        .iter()
        .filter_map(|service| match (&service.host, &service.run) {
            (Some(host), Some(run)) => Some((host, run, &service.color)),
            _ => None,
        })
        .map(|(host, run, color)| {
            let colour = match color {
                Some(color) => {
                    color
                        .parse::<owo_colors::DynColors>()
                        .map_err(|_| {
                            format!(
                                "{host}: color `{color}` is not one owo-colors knows"
                            )
                        })?
                }
                None => {
                    owo_colors::DynColors::Ansi(
                        [
                            AnsiColors::BrightRed,
                            AnsiColors::BrightGreen,
                            AnsiColors::BrightYellow,
                            AnsiColors::BrightBlue,
                            AnsiColors::BrightMagenta,
                            AnsiColors::BrightCyan,
                        ][host.bytes().map(usize::from).sum::<usize>() % 6],
                    )
                }
            };
            let mut child = tokio::process::Command::new("sh")
                .args(["-c", run])
                .process_group(0)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| format!("{host}: {error}"))?;
            let prefix = format!("{host:width$} |");
            let stdout = child.stdout.take().ok_or(format!("{host}: no stdout"))?;
            let out = prefix.clone();
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", out.color(colour));
                }
            });
            let stderr = child.stderr.take().ok_or(format!("{host}: no stderr"))?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", prefix.color(colour));
                }
            });
            tracing::info!("{host} started `{run}`, pid {:?}", child.id());
            Ok::<_, Box<dyn std::error::Error>>(child)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut config = rustls::ServerConfig::builder_with_provider(
            std::sync::Arc::new(provider),
        )
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_cert_resolver(std::sync::Arc::new(resolver));
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    let tls = axum_server::tls_rustls::RustlsConfig::from_config(
        std::sync::Arc::new(config),
    );
    let mut phpfm = phpfm(wp_dir)?;
    let mut frpc = frpc(frpc_dir)?;
    let client = reqwest::Client::new();
    let apps = Router::new()
        .nest(
            "/api/care",
            Router::new()
                .merge(crate::care::list_doc::route::route())
                .merge(crate::care::list_shift::route::route())
                .merge(crate::care::list_holiday::route::route())
                .merge(crate::care::list_nearby_shift::route::route())
                .merge(crate::care::list_rota::route::route())
                .merge(crate::care::list_slot::route::route())
                .merge(crate::care::list_weight::route::route())
                .merge(crate::care::list_whitelist::route::route())
                .merge(crate::care::solve_rota::route::route()),
        )
        .nest("/api/user", Router::new().merge(crate::user::route::route()))
        .nest("/api/chat", Router::new().merge(crate::chat::route::route()))
        .nest(
            "/api/travel",
            Router::new().merge(crate::travel::compute_journey::route::route()),
        )
        .nest("/api/geo", Router::new().merge(crate::geo::route::route()))
        .nest(
            "/api/music",
            Router::new()
                .merge(crate::music::upload_song::route::route())
                .merge(crate::music::upload_image::route::route())
                .merge(crate::music::extract_genre::route::route())
                .merge(crate::music::extract_image::route::route())
                .merge(crate::music::extract_lyrics::route::route())
                .merge(crate::music::list_asset::route::route())
                .merge(crate::music::list_asset_link::route::route())
                .merge(crate::music::list_line::route::route())
                .merge(crate::music::list_lyrics::route::route())
                .route("/", post(crate::music::api::handler::api)),
        )
        .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(axum::middleware::from_fn(log_requests))
        .with_state(crate::commands::serve::AppState {
            database: std::sync::Arc::new(database),
            geo_database_url: geo_database_url.to_string(),
            motis_url: motis_url.to_string(),
            fs_url: media_dir.to_string_lossy().into_owned(),
            weight_solver_max_seconds,
            weight_solver_workers,
        });
    let root = Router::new()
        .merge(apps)
        .route("/blog", get(|| async { Redirect::temporary("/blog/") }))
        .nest(
            "/blog/",
            wordpress_service::commands::serve::start_server(wp_dir, php_fpm).await?,
        )
        .merge(web(web_dir, media_dir).await?);
    let root = services
        .iter()
        .fold(
            root,
            |root, service| {
                let (Some(path), Some(addr)) = (&service.path, &service.addr) else {
                    return root
                };
                let proxy = client.clone();
                let slash = format!("{path}/");
                let target = slash.clone();
                let addr = addr.clone();
                let strip_prefix = service.strip_prefix;
                root.route(
                        path,
                        get(move || async move { Redirect::temporary(&target) }),
                    )
                    .nest(
                        &slash,
                        Router::new()
                            .fallback(move |request| forward(
                                proxy.clone(),
                                addr.clone(),
                                strip_prefix,
                                request,
                            )),
                    )
            },
        );
    let services = std::sync::Arc::new(services);
    let router = Router::new()
        .fallback(move |request: Request| {
            let root = root.clone();
            let client = client.clone();
            let services = services.clone();
            async move {
                let host = match request.uri().authority() {
                    Some(authority) => authority.host().to_string(),
                    None => {
                        request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?
                            .split(':')
                            .next()
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_string()
                    }
                };
                match services
                    .iter()
                    .find(|service| {
                        service.host.as_deref() == Some(host.as_str())
                            || service.host.as_deref() == host.strip_prefix("www.")
                    })
                {
                    Some(Service { addr: Some(addr), path: None, .. }) => {
                        forward(client, addr.clone(), false, request).await
                    }
                    _ => {
                        let Ok(response) = root.oneshot(request).await;
                        Ok(response)
                    }
                }
            }
        });
    tokio::spawn(
        axum_server::bind("0.0.0.0:80".parse::<std::net::SocketAddr>()?)
            .serve(
                Router::new()
                    .fallback(|request: Request| async move {
                        let host = request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?;
                        Ok::<
                            _,
                            StatusCode,
                        >(
                            Redirect::permanent(
                                &format!("https://{host}{}", request.uri()),
                            ),
                        )
                    })
                    .into_make_service(),
            ),
    );
    let mut terminate = tokio::signal::unix::signal(
        tokio::signal::unix::SignalKind::terminate(),
    )?;
    tokio::select! {
        served = axum_server::bind_rustls("0.0.0.0:443".parse::< std::net::SocketAddr >
        () ?, tls).serve(router.into_make_service_with_connect_info::<
        std::net::SocketAddr > ()) => served ?, interrupted = tokio::signal::ctrl_c() =>
        interrupted ?, _ = terminate.recv() => {}
    }
    tracing::info!("interrupting php-fpm, frpc and every service");
    for pid in [phpfm.id(), frpc.id()].into_iter().flatten() {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGINT) };
    }
    for pid in childs.iter().filter_map(|child| child.id()) {
        unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGINT) };
    }
    let stopped = async {
        phpfm.wait().await?;
        frpc.wait().await?;
        for mut child in childs {
            child.wait().await?;
        }
        Ok::<_, std::io::Error>(())
    };
    if tokio::time::timeout(std::time::Duration::from_secs(5), stopped).await.is_err() {
        tracing::warn!("a child is still running after 5 s, killing");
    }
    Ok(())
}
async fn forward(
    client: reqwest::Client,
    upstream: String,
    strip_prefix: bool,
    request: Request,
) -> Result<Response, StatusCode> {
    let path = match strip_prefix {
        true => request.uri().path_and_query(),
        false => {
            request
                .extensions()
                .get::<OriginalUri>()
                .and_then(|uri| uri.path_and_query())
        }
    }
        .map(|path| path.as_str().to_string())
        .ok_or(StatusCode::BAD_REQUEST)?;
    let (parts, body) = request.into_parts();
    let mut upstream_request = client.request(parts.method, format!("{upstream}{path}"));
    for (name, value) in &parts.headers {
        if name != HOST && name != CONTENT_LENGTH && name != TRANSFER_ENCODING
            && name != CONNECTION
        {
            upstream_request = upstream_request.header(name, value);
        }
    }
    let upstream_response = upstream_request
        .body(reqwest::Body::wrap_stream(body.into_data_stream()))
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let mut response = Response::builder().status(upstream_response.status());
    for (name, value) in upstream_response.headers() {
        if name != TRANSFER_ENCODING && name != CONNECTION {
            response = response.header(name, value);
        }
    }
    response
        .body(Body::from_stream(upstream_response.bytes_stream()))
        .map_err(|_| StatusCode::BAD_GATEWAY)
}
async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let ip = match request.headers().get("x-forwarded-for").map(|value| value.to_str()) {
        Some(Ok(forwarded)) => {
            match forwarded.split(',').next() {
                Some(first) => first.trim().to_string(),
                None => "?".to_string(),
            }
        }
        _ => "?".to_string(),
    };
    let host = match request
        .headers()
        .get("x-forwarded-host")
        .or_else(|| request.headers().get(axum::http::header::HOST))
        .map(|value| value.to_str())
    {
        Some(Ok(forwarded)) => {
            match forwarded.split(':').next() {
                Some(first) => first.trim().to_string(),
                None => "?".to_string(),
            }
        }
        _ => "?".to_string(),
    };
    let start = Instant::now();
    let response = next.run(request).await;
    let duration_ms = start.elapsed().as_millis();
    let status = response.status();
    match status.is_client_error() || status.is_server_error() {
        true => {
            let (parts, body) = response.into_parts();
            let bytes = match axum::body::to_bytes(body, usize::MAX).await {
                Ok(bytes) => bytes,
                Err(_) => axum::body::Bytes::new(),
            };
            let error = String::from_utf8_lossy(&bytes);
            match status.is_server_error() {
                true => {
                    tracing::event!(
                        tracing::Level::ERROR, path = % uri, host = % host, method = %
                        method, status = status.as_u16(), duration_ms, ip = % ip, error =
                        % error,
                    )
                }
                false => {
                    tracing::event!(
                        tracing::Level::WARN, path = % uri, host = % host, method = %
                        method, status = status.as_u16(), duration_ms, ip = % ip, error =
                        % error,
                    )
                }
            }
            Response::from_parts(parts, axum::body::Body::from(bytes))
        }
        false => {
            tracing::event!(
                tracing::Level::INFO, path = % uri, host = % host, method = % method,
                status = status.as_u16(), duration_ms, ip = % ip,
            );
            response
        }
    }
}
pub fn frpc(
    dir: &std::path::Path,
) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut frpc = tokio::process::Command::new("frpc")
        .args(["-c", "femi.toml"])
        .current_dir(dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("frpc: {error}"))?;
    let stdout = frpc.stdout.take().ok_or("frpc: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "frpc     |".white());
        }
    });
    let stderr = frpc.stderr.take().ok_or("frpc: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "frpc     |".white());
        }
    });
    Ok(frpc)
}
pub fn phpfm(
    wordpress: &std::path::Path,
) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut phpfm = tokio::process::Command::new("/opt/homebrew/opt/php/sbin/php-fpm")
        .arg("-F")
        .current_dir(wordpress)
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("php-fpm: {error}"))?;
    let stderr = phpfm.stderr.take().ok_or("php-fpm: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "php-fpm  |".blue());
        }
    });
    Ok(phpfm)
}
pub fn spring(
    dir: &std::path::Path,
) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut spring = tokio::process::Command::new("npm")
        .args(["start"])
        .current_dir(dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("spring: {error}"))?;
    let stdout = spring.stdout.take().ok_or("spring: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "spring   |".bright_magenta());
        }
    });
    let stderr = spring.stderr.take().ok_or("spring: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "spring   |".bright_magenta());
        }
    });
    Ok(spring)
}
pub async fn web(
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
) -> Result<Router, Box<dyn std::error::Error>> {
    let metadata = tokio::fs::metadata(web_dir)
        .await
        .map_err(|error| format!("{}: {error}", web_dir.display()))?;
    if !metadata.is_dir() {
        return Err(format!("{}: not a directory", web_dir.display()).into());
    }
    let metadata = tokio::fs::metadata(media_dir)
        .await
        .map_err(|error| format!("{}: {error}", media_dir.display()))?;
    if !metadata.is_dir() {
        return Err(format!("{}: not a directory", media_dir.display()).into());
    }
    Ok(
        Router::new()
            .fallback_service(
                ServeDir::new(web_dir)
                    .fallback(
                        ServeDir::new(media_dir)
                            .fallback(ServeFile::new(web_dir.join("index.html"))),
                    ),
            )
            .layer(
                SetResponseHeaderLayer::overriding(
                    HeaderName::from_static("document-isolation-policy"),
                    HeaderValue::from_static("isolate-and-credentialless"),
                ),
            ),
    )
}
