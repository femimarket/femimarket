use super::*;
pub(super) async fn log_requests(request: Request, next: Next) -> Response {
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
