use super::*;
pub(super) async fn forward(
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
