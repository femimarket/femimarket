// Matrix beside femi.market on one machine: Matrix's Traefik answers the Matrix sites behind this server.

// Matrix's discovery files for @user:femi.market, fetched from the Matrix server at matrix_url and passed back as
// it sent them: femi.market's HTTPS reaches this server, so no proxy in front can answer these paths.
pub fn matrix_well_known(matrix_url: &'static str) -> axum::Router {
    axum::Router::new().route(
        "/.well-known/matrix/{*name}",
        axum::routing::get(
            move |axum::extract::Path(name): axum::extract::Path<String>| async move {
                let answer = reqwest::get(format!("{matrix_url}/.well-known/matrix/{name}"))
                    .await
                    .map_err(|_| {
                        (
                            axum::http::StatusCode::BAD_GATEWAY,
                            "the Matrix server did not answer",
                        )
                    })?;
                let status = answer.status();
                let headers = answer.headers().clone();
                let body = answer.bytes().await.map_err(|_| {
                    (
                        axum::http::StatusCode::BAD_GATEWAY,
                        "the Matrix server's answer broke off",
                    )
                })?;
                let mut response = axum::response::Response::new(axum::body::Body::from(body));
                *response.status_mut() = status;
                *response.headers_mut() = headers;
                Ok::<_, (axum::http::StatusCode, &'static str)>(response)
            },
        ),
    )
}

// A port-443 connection whose site is one of hosts (comma separated) goes to Matrix's Traefik at matrix_https still
// encrypted, so Traefik answers it with Matrix's own certificate: then None. Any other connection comes back.
pub async fn matrix_connection(
    mut stream: tokio::net::TcpStream,
    hosts: &str,
    matrix_https: &str,
) -> Option<tokio::net::TcpStream> {
    // The browser's first message names the site: at most one TLS record, 16384 bytes and a 5-byte header. peek
    // leaves it in the connection for whoever answers; a message split over two packets is peeked again until whole.
    let mut hello = [0u8; 16384 + 5];
    let mut name = None;
    for _ in 0..100 {
        let read = stream.peek(&mut hello).await.ok()?;
        let mut acceptor = rustls::server::Acceptor::default();
        acceptor.read_tls(&mut &hello[..read]).ok()?;
        match acceptor.accept() {
            Ok(Some(accepted)) => {
                name = accepted.client_hello().server_name().map(str::to_owned);
                break;
            }
            Ok(None) => tokio::time::sleep(std::time::Duration::from_millis(10)).await,
            Err(_) => return None,
        }
    }
    if !name.is_some_and(|name| hosts.split(',').any(|host| host == name)) {
        return Some(stream);
    }
    let mut matrix = tokio::net::TcpStream::connect(matrix_https).await.ok()?;
    let _ = tokio::io::copy_bidirectional(&mut stream, &mut matrix).await;
    None
}
