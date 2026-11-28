// The server: the splash, music_songs and homecare_user screens beside the web app's files, over HTTPS. It needs no settings.
mod other;

use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, HOST};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::{SetResponseHeader, SetResponseHeaderLayer};

#[tokio::main]
async fn main() -> Result<(), &'static str> {
    // The old server's terminal log: compact lines, and each span when it opens and closes.
    tracing_subscriber::fmt()
        .compact()
        .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
            "%Y-%m-%d %H:%M:%S%.3f".to_string(),
        ))
        // Colours in a terminal, plain text in a log file.
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .with_span_events(
            tracing_subscriber::fmt::format::FmtSpan::NEW
                | tracing_subscriber::fmt::format::FmtSpan::CLOSE,
        )
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(tracing_subscriber::filter::LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();

    // cert.crt covers femi.market and www.femi.market. It and key.key sit in the server's config folder from the
    // directories crate: you copy them there.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dirs = &*rust::core::dirs::DIRS;
    let tls = axum_server::tls_rustls::RustlsConfig::from_pem_file(
        dirs.config_dir().join("cert.crt"),
        dirs.config_dir().join("key.key"),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, folder = %dirs.config_dir().display(), "certificate");
        "cert.crt and key.key could not be read from the config folder"
    })?;

    // splash, music_songs, homecare_user, timesheet and lyrics answer at the addresses they name themselves. Every other path is a file of the
    // web app, which Gradle builds into the server's cache folder, and an unknown one is index.html, so a screen
    // path like /music-songs opens the app.
    let mut router = Router::new()
        .merge(rust::splash::route())
        .merge(rust::music_songs::route())
        .merge(rust::homecare_user::route())
        .merge(rust::timesheet::route())
        .merge(rust::lyrics::route());
    // MATRIX_URL in .cargo/config.toml, kept in the program at build time: Matrix's discovery files for
    // @user:femi.market. Without it, none.
    if let Some(matrix_url) = option_env!("MATRIX_URL") {
        router = router.merge(other::matrix_well_known(matrix_url));
    }
    let router = router
        // The browser asks again before using a saved app file, so a new build reaches it at once. A screen that
        // does not exist answers 404, so the app shows its 404 page instead of reading index.html as a screen.
        .fallback_service(SetResponseHeader::overriding(
            tower::Layer::layer(
                &axum::middleware::from_fn(|request: Request, next: axum::middleware::Next| async move {
                    if request.uri().path().ends_with(".hcl") {
                        return (StatusCode::NOT_FOUND, "there is no page at that address").into_response();
                    }
                    next.run(request).await
                }),
                ServeDir::new(dirs.cache_dir())
                    .fallback(ServeFile::new(dirs.cache_dir().join("index.html"))),
            ),
            CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("document-isolation-policy"),
            HeaderValue::from_static("isolate-and-credentialless"),
        ))
        // One line per request in Morgan's dev shape, method url status time - size, and on a 4xx or 5xx
        // the answer's text as the error, at warn or error.
        .layer(axum::middleware::from_fn(
            |request: Request, next: axum::middleware::Next| async move {
                let started = std::time::Instant::now();
                let method = request.method().clone();
                let uri = request.uri().clone();
                let response = next.run(request).await;
                let status = response.status();
                let ms = started.elapsed().as_secs_f64() * 1000.0;
                let length = response
                    .headers()
                    .get(axum::http::header::CONTENT_LENGTH)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("-")
                    .to_string();
                let line = format!("{method} {} {} {ms:.3} ms - {length}", uri.path(), status.as_u16());
                if !status.is_client_error() && !status.is_server_error() {
                    tracing::info!("{line}");
                    return response;
                }
                let (parts, body) = response.into_parts();
                let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap_or_default();
                let error = String::from_utf8_lossy(&bytes);
                if status.is_server_error() {
                    tracing::error!(error = %error, "{line}");
                } else {
                    tracing::warn!(error = %error, "{line}");
                }
                axum::response::Response::from_parts(parts, axum::body::Body::from(bytes))
            },
        ));

    // Port 80 only sends browsers to HTTPS.
    tokio::spawn(
        axum_server::bind(std::net::SocketAddr::from(([0, 0, 0, 0], 80))).serve(
            Router::new()
                .fallback(|request: Request| async move {
                    let host = request
                        .headers()
                        .get(HOST)
                        .ok_or(StatusCode::BAD_REQUEST)?
                        .to_str()
                        .map_err(|_| StatusCode::BAD_REQUEST)?;
                    Ok::<_, StatusCode>(Redirect::permanent(&format!(
                        "https://{host}{}",
                        request.uri()
                    )))
                })
                .into_make_service(),
        ),
    );

    // Port 443: each connection is decrypted with cert.crt and answered by the router.
    let listener = tokio::net::TcpListener::bind(std::net::SocketAddr::from(([0, 0, 0, 0], 443)))
        .await
        .map_err(|_| "port 443 could not be opened")?;
    let tls = tokio_rustls::TlsAcceptor::from(tls.get_inner());
    loop {
        let Ok((stream, address)) = listener.accept().await else {
            continue;
        };
        let tls = tls.clone();
        let router = router.clone();
        tokio::spawn(async move {
            // MATRIX_HOSTS and MATRIX_HTTPS in .cargo/config.toml: a connection for one of the Matrix sites goes to
            // Matrix's Traefik still encrypted. Without them, every connection is the router's.
            let stream = match (option_env!("MATRIX_HOSTS"), option_env!("MATRIX_HTTPS")) {
                (Some(hosts), Some(matrix_https)) => {
                    match other::matrix_connection(stream, hosts, matrix_https).await {
                        Some(stream) => stream,
                        None => return,
                    }
                }
                _ => stream,
            };
            let Ok(stream) = tls.accept(stream).await else {
                return;
            };
            // The visitor's address for splash's log, as axum_server gave it before.
            let service = router.layer(axum::Extension(axum::extract::ConnectInfo(address)));
            let _ =
                hyper_util::server::conn::auto::Builder::new(hyper_util::rt::TokioExecutor::new())
                    .serve_connection_with_upgrades(
                        hyper_util::rt::TokioIo::new(stream),
                        hyper_util::service::TowerToHyperService::new(service),
                    )
                    .await;
        });
    }
}
