// The server: the splash and music_songs screens beside the web app's files, over HTTPS. It needs no settings.
use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, HOST};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::Redirect;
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
    let dirs = directories::ProjectDirs::from("market", "femi", "thebestapps")
        .ok_or("this user has no home folder for the server's config")?;
    let tls = axum_server::tls_rustls::RustlsConfig::from_pem_file(
        dirs.config_dir().join("cert.crt"),
        dirs.config_dir().join("key.key"),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, folder = %dirs.config_dir().display(), "certificate");
        "cert.crt and key.key could not be read from the config folder"
    })?;

    // splash and music_songs answer at the /api addresses they name themselves. Every other path is a file of the
    // web app, which Gradle builds into the server's cache folder, and an unknown one is index.html, so a screen
    // path like /music-songs opens the app.
    let router = Router::new()
        .merge(rust::splash::route())
        .merge(rust::music_songs::route())
        // The browser asks again before using a saved app file, so a new build reaches it at once.
        .fallback_service(SetResponseHeader::overriding(
            ServeDir::new(dirs.cache_dir())
                .fallback(ServeFile::new(dirs.cache_dir().join("index.html"))),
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
    axum_server::bind_rustls(std::net::SocketAddr::from(([0, 0, 0, 0], 443)), tls)
        .serve(router.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .await
        .map_err(|error| {
            tracing::error!(%error, "https");
            "the HTTPS server stopped"
        })?;
    Ok(())
}
