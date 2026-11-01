use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, OriginalUri, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_TYPE, COOKIE, HOST};
use axum::response::{IntoResponse, Redirect, Response};
use fastcgi_client::{Client, Params};
use std::sync::Arc;
use tower::Service;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeFile;

pub struct Wordpress {
    pub root: std::path::PathBuf,
    pub php_fpm: String,
}

pub async fn start_server(
    root: &std::path::Path,
    php_fpm: &str,
) -> Result<Router, Box<dyn std::error::Error>> {
    tracing::info!("Starting server");
    let metadata = tokio::fs::metadata(root)
        .await
        .map_err(|error| format!("{}: {error}", root.display()))?;
    if !metadata.is_dir() {
        return Err(format!("{}: not a directory", root.display()).into());
    }
    Ok(Router::new()
        .fallback(wordpress)
        .layer(CompressionLayer::new())
        .with_state(Arc::new(Wordpress {
            root: root.to_path_buf(),
            php_fpm: php_fpm.to_string(),
        })))
}

async fn wordpress(
    State(wordpress): State<Arc<Wordpress>>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Result<Response, StatusCode> {
    let path = request.uri().path().to_string();
    if path.split('/').any(|segment| segment == "..") {
        return Err(StatusCode::NOT_FOUND);
    }
    let (script_path, path_info) = match path.find(".php/") {
        Some(split) => (&path[..split + 4], &path[split + 4..]),
        None => (path.as_str(), ""),
    };
    let target = wordpress.root.join(script_path.trim_start_matches('/'));
    let (file, path_info) = match tokio::fs::metadata(&target).await {
        Ok(metadata) if metadata.is_dir() => {
            if !path.ends_with('/') {
                let original = request
                    .extensions()
                    .get::<OriginalUri>()
                    .map(|OriginalUri(uri)| uri.path().to_string())
                    .unwrap_or_else(|| path.clone());
                return Ok(Redirect::permanent(&format!("{original}/")).into_response());
            }
            (target.join("index.php"), "")
        }
        Ok(_) => (target, path_info),
        Err(_) => (wordpress.root.join("index.php"), ""),
    };
    if !file.extension().is_some_and(|extension| extension == "php") {
        let Ok(response) = ServeFile::new(file).call(request).await;
        return Ok(response.into_response());
    }
    let (parts, body) = request.into_parts();
    let original = parts
        .extensions
        .get::<OriginalUri>()
        .map(|OriginalUri(uri)| uri.clone())
        .unwrap_or_else(|| parts.uri.clone());
    let host = match original.authority().or(parts.uri.authority()) {
        Some(authority) => authority.as_str().to_string(),
        None => parts
            .headers
            .get(HOST)
            .and_then(|host| host.to_str().ok())
            .ok_or(StatusCode::BAD_REQUEST)?
            .to_string(),
    };
    let server_name = host
        .split(':')
        .next()
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_string();
    let script_name = format!(
        "/{}",
        file.strip_prefix(&wordpress.root)
            .map_err(|error| {
                tracing::error!("{error}");
                StatusCode::BAD_GATEWAY
            })?
            .display()
    );
    let body = axum::body::to_bytes(body, usize::MAX)
        .await
        .map_err(|error| {
            tracing::error!("{error}");
            StatusCode::BAD_GATEWAY
        })?;
    let mut params = Params::default()
        .request_method(parts.method.as_str().to_string())
        .script_filename(file.display().to_string())
        .script_name(script_name.clone())
        .query_string(original.query().unwrap_or("").to_string())
        .request_uri(
            original
                .path_and_query()
                .map(|path| path.as_str())
                .unwrap_or("/")
                .to_string(),
        )
        .document_root(wordpress.root.display().to_string())
        .document_uri(format!("{script_name}{path_info}"))
        .remote_addr(peer.ip().to_string())
        .remote_port(peer.port())
        .server_name(server_name)
        .server_port(443)
        .server_protocol(format!("{:?}", parts.version))
        .content_type(
            parts
                .headers
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("")
                .to_string(),
        )
        .content_length(body.len())
        .custom("GATEWAY_INTERFACE", "CGI/1.1")
        .custom("SERVER_SOFTWARE", "wordpress-service")
        .custom("REQUEST_SCHEME", "https")
        .custom("HTTPS", "on")
        .custom("PATH_INFO", path_info.to_string())
        .custom(
            "PATH_TRANSLATED",
            if path_info.is_empty() {
                String::new()
            } else {
                wordpress
                    .root
                    .join(path_info.trim_start_matches('/'))
                    .display()
                    .to_string()
            },
        )
        .custom("AUTH_TYPE", "")
        .custom("REMOTE_HOST", peer.ip().to_string())
        .custom("REMOTE_IDENT", "")
        .custom("REMOTE_USER", "")
        .custom("HTTP_HOST", host);
    for name in parts.headers.keys() {
        let values: Vec<&str> = parts
            .headers
            .get_all(name)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        let separator = if name == COOKIE { "; " } else { ", " };
        params = params.custom(
            format!(
                "HTTP_{}",
                name.as_str().to_ascii_uppercase().replace('-', "_")
            ),
            values.join(separator),
        );
    }
    let stream = tokio::net::TcpStream::connect(&wordpress.php_fpm)
        .await
        .map_err(|error| {
            tracing::error!("{}: {error}", wordpress.php_fpm);
            StatusCode::BAD_GATEWAY
        })?;
    let output = Client::new_tokio(stream)
        .execute_once(fastcgi_client::Request::new_tokio(
            params,
            std::io::Cursor::new(body),
        ))
        .await
        .map_err(|error| {
            tracing::error!("{error}");
            StatusCode::BAD_GATEWAY
        })?;
    let response: axum::http::Response<Vec<u8>> = output.try_into().map_err(|error| {
        tracing::error!("{error}");
        StatusCode::BAD_GATEWAY
    })?;
    Ok(response.map(Body::from))
}

pub async fn serve(
    root: &std::path::Path,
    php_fpm: &str,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let app = start_server(root, php_fpm).await?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("serving on {}", listener.local_addr()?);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
