use crate::core::table::Table;
use crate::splash::blob::log::Log;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Request};
use axum::http::{StatusCode, header};
use axum::response::Response;
use tower::ServiceExt;
use zerocopy::{FromBytes, FromZeros};

pub mod blob;

pub struct State {
    // Mutex: Only for writing request/event logs on completion
    pub log: std::sync::Mutex<Table<Log>>,
    // The folder of the tables.
    pub dir: &'static std::path::Path,
}

impl State {
    // A caller's address as a Log row's ip: an IPv4 address in its IPv6 form.
    fn ip(address: std::net::SocketAddr) -> [u8; 16] {
        match address.ip() {
            std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
            std::net::IpAddr::V6(ip) => ip.octets(),
        }
    }
}

static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

pub const LOG_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GiB, sparse: 3.3 million log rows

// The apps' icons and videos, next to the page.
const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/splash/assets");

// The page, read from disk on every request, so an edit shows on the next load without a rebuild.
const INDEX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/splash/index.hcl");

// The platform's splash folders, from the directories crate: data for the tables, in a folder named after this module.
static DIRS: std::sync::OnceLock<directories::ProjectDirs> = std::sync::OnceLock::new();
static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn route() -> Router {
    let dirs = DIRS.get_or_init(|| {
        directories::ProjectDirs::from("market", "femi", "thebestapps")
            .expect("this user has no home folder for the splash data")
    });
    let dir = DIR.get_or_init(|| {
        dirs.data_dir().join(
            module_path!()
                .rsplit("::")
                .next()
                .expect("the module path has a name"),
        )
    });
    std::fs::create_dir_all(dir).expect("could not make the splash data folder");
    let state: &'static State = STATE.get_or_init(|| {
        let log = Table::<Log>::open(dir, LOG_BYTES, ()).expect("could not open log table");
        State {
            log: std::sync::Mutex::new(log),
            dir,
        }
    });

    Router::new()
        .route("/api", axum::routing::get(get_index))
        .route("/api/splash/file/{name}", axum::routing::get(get_file))
        .route("/api/splash/log", axum::routing::post(post_log))
        .route_layer(axum::middleware::from_fn_with_state(state, log_request))
        .with_state(state)
}

async fn get_index() -> Result<Response, (StatusCode, &'static str)> {
    let source = tokio::fs::read_to_string(INDEX).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the page could not be read",
        )
    })?;
    let mut page = Vec::new();
    crate::core::hcl::command(&source, &mut page)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    let body = Body::from(page);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/hcl+json")
        .body(body)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the answer could not be built",
            )
        })?;
    Ok(response)
}

async fn get_file(
    Path(name): Path<String>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    if name.contains('/') || name.contains("..") {
        return Err((StatusCode::BAD_REQUEST, "a file name has no / and no .."));
    }
    let file = format!("{ASSETS}/{name}");
    let Ok(served) = tower_http::services::ServeFile::new(file)
        .oneshot(request)
        .await;
    let (parts, file_body) = served.into_parts();
    let body = Body::new(file_body);
    Ok(Response::from_parts(parts, body))
}

async fn post_log(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    posted: axum::body::Bytes,
) -> Result<Response, (StatusCode, &'static str)> {
    // The page's Log row; the server writes over the fields it owns: time, ip and status.
    let mut row = Log::read_from_bytes(&posted)
        .map_err(|_| (StatusCode::BAD_REQUEST, "a log is one 640-byte Log row"))?;
    if !(Log::KIND_OPENED..=Log::KIND_VIDEO_FAILED).contains(&row.kind) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "a page's log kind is one of the frontend KIND_ consts",
        ));
    }
    row.time = chrono::Utc::now().timestamp_millis();
    row.status = 200;
    row.ip = State::ip(address);
    let mut log = state.log.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the log table is poisoned",
        )
    })?;
    log.append(&mut row).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the log row could not be written",
        )
    })?;
    let body = Body::empty();
    Ok(Response::new(body))
}

async fn log_request(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    request: Request,
    next: axum::middleware::Next,
) -> Response {
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    let path = request.uri().path();
    // What the request is: the page, one of its files, or an event the page posted.
    row.kind = match path.split('/').nth(3) {
        Some("file") => Log::KIND_FILE,
        Some("log") => Log::KIND_EVENT,
        _ => Log::KIND_PAGE,
    };
    let query = path.as_bytes();
    let length = query.len().min(row.query.len());
    row.query[..length].copy_from_slice(&query[..length]);
    row.ip = State::ip(address);
    let response = next.run(request).await;
    row.status = response.status().as_u16();
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::warn!("the splash log table is poisoned"))
        .map(|mut log| {
            log.append(&mut row)
                .inspect_err(|error| tracing::warn!(%error, "a splash request is not in the log"))
        });
    response
}
