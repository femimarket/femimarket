use crate::core::table::{Table, TableError};
use crate::music_songs::blob::like::Like;
use crate::music_songs::blob::log::Log;
use crate::music_songs::blob::search::Search;
use crate::music_songs::blob::song::Song;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, Request};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Basic;
use axum_extra::typed_header::TypedHeaderRejection;
use tower::ServiceExt;
use zerocopy::{FromBytes, FromZeros, IntoBytes};

pub mod blob;

pub struct State {
    // 100% Lock-Free: 100 concurrent searches read directly in parallel
    pub songs: Table<Song>,
    // One search table per first byte, in SEARCH_TABLES' order: search[0] holds the keys starting with 'a'.
    pub search: [Table<Search>; 62],

    // Mutex: Only for writing request/event logs on completion
    pub log: std::sync::Mutex<Table<Log>>,
    pub like: std::sync::Mutex<Table<Like>>,

    // The shared username, then zeros to 32 bytes, read from the music_songs config folder: a Log row's who as it is,
    // and the key a song's audio link carries.
    pub username: [u8; 32],
    // The config folder: its authbasic file holds the Basic logins, one `name password` line each.
    pub config: &'static std::path::Path,
    // The folder of the tables; the songs' files are in its files/ folder.
    pub dir: &'static std::path::Path,
}

#[derive(serde::Deserialize)]
struct SearchQuery {
    // The typed text, cut to 55 bytes; empty is a bad request.
    q: String,
    // How many results the client already has.
    skip: usize,
}

#[derive(serde::Deserialize)]
struct ListQuery {
    // How many songs the client already has.
    skip: usize,
}

#[derive(serde::Deserialize)]
struct FileQuery {
    // A login name from the authbasic file, on a link the audio player opens when the page knows the name it logged
    // in with: that player cannot send Basic auth, so a keyed link needs no login. A link without it needs the login,
    // which a browser sends itself.
    key: Option<String>,
}

// Every error a Songs request can end in, and the reply each one is.
pub enum AppError {
    // No Basic login, or one the authbasic file does not hold.
    Unauthorized,
    // Any other refusal, with its status and its text.
    Status(StatusCode, &'static str),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                [(header::WWW_AUTHENTICATE, "Basic realm=\"music songs\"")],
                "Log in to see your songs.",
            )
                .into_response(),
            AppError::Status(status, text) => (status, text).into_response(),
        }
    }
}

// A (status, text) refusal, as the checks below write them: ? turns it into AppError::Status.
impl From<(StatusCode, &'static str)> for AppError {
    fn from((status, text): (StatusCode, &'static str)) -> Self {
        AppError::Status(status, text)
    }
}

impl State {
    // The Basic login a request sent, checked against the authbasic file, read on every request so a new line
    // works at once.
    async fn authorize(
        &self,
        auth: &Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    ) -> Result<(), AppError> {
        let TypedHeader(Authorization(basic)) =
            auth.as_ref().map_err(|_| AppError::Unauthorized)?;
        // No authbasic file is the server's fault, not the visitor's: no login could work, so none is asked for.
        let logins = tokio::fs::read_to_string(self.config.join("authbasic"))
            .await
            .map_err(|_| {
                AppError::Status(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Songs can't check logins. The server has no authbasic file. Add one to its config folder.",
                )
            })?;
        if !logins
            .lines()
            .any(|line| line.split_once(' ') == Some((basic.username(), basic.password())))
        {
            return Err(AppError::Unauthorized);
        }
        Ok(())
    }

    // The search table of a search's first byte: SEARCH_TABLES' order, a-z, then 0-9, then A-Z.
    fn search_table(&self, first: u8) -> Result<&Table<Search>, (StatusCode, &'static str)> {
        match first {
            b'a'..=b'z' => Ok(&self.search[(first - b'a') as usize]),
            b'0'..=b'9' => Ok(&self.search[(first - b'0' + 26) as usize]),
            b'A'..=b'Z' => Ok(&self.search[(first - b'A' + 36) as usize]),
            _ => Err((
                StatusCode::BAD_REQUEST,
                "No songs found. Searches can't start with a symbol. Start your search with a letter or a number.",
            )),
        }
    }

    // A caller's address as a Log row's ip: an IPv4 address in its IPv6 form.
    fn ip(address: std::net::SocketAddr) -> [u8; 16] {
        match address.ip() {
            std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
            std::net::IpAddr::V6(ip) => ip.octets(),
        }
    }
}

impl SearchQuery {
    fn valid(&self) -> Result<(), (StatusCode, &'static str)> {
        if self.q.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                "No search was made. The search box was empty. Type a word to search.",
            ));
        }
        Ok(())
    }
}

impl FileQuery {
    fn valid(&self, state: &State) -> Result<(), (StatusCode, &'static str)> {
        let Some(key) = &self.key else {
            return Ok(());
        };
        // The same logins authorize checks, so the name the page logged in with is a key that works.
        let logins = std::fs::read_to_string(state.config.join("authbasic")).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Songs can't check logins. The server has no authbasic file. Add one to its config folder.",
            )
        })?;
        if !logins
            .lines()
            .any(|line| line.split_once(' ').map(|(name, _)| name) == Some(key.as_str()))
        {
            return Err((
                StatusCode::FORBIDDEN,
                "This song can't be played. Its link has the wrong key. Log in again to get a new link.",
            ));
        }
        Ok(())
    }
}

static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

pub const SONG_BYTES: u64 = 512 * 1024 * 1024; // 512 MB, sparse: 121,000 songs, past the 100x of 1,000 REQUIREMENTS asks
pub const SEARCH_BYTES: u64 = 64 * 1024 * 1024 * 1024; // 64 GiB, sparse, per search table: 100,000 songs of 300-word lyrics took 201 GB over the 62
pub const LOG_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GiB, sparse: 3.3 million log rows, about 20 months of one busy user
pub const LIKE_BYTES: u64 = 16 * 1024 * 1024; // 16 MB, sparse: 131,000 like rows

pub const PAGE: usize = 20;

// The pages, read from disk on every request, so an edit shows on the next load without a rebuild.
const INDEX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/music_songs/index.hcl");
const PLAYER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/music_songs/player.hcl");

// The first bytes that have a search table: a-z, 0-9, A-Z. Each table's folder is its byte's number, since
// macOS treats folders "a" and "A" as one.
pub const SEARCH_TABLES: [u8; 62] =
    *b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

// How many search tables build at once: each sorts its rows in memory.
pub const SEARCH_BUILDERS: usize = 8;

// Every rating as one byte, so get_like answers with a slice of it and copies nothing.
static RATINGS: [u8; 256] = {
    let mut ratings = [0u8; 256];
    let mut rating = 0;
    while rating < 256 {
        ratings[rating] = rating as u8;
        rating += 1;
    }
    ratings
};

// The platform's music_songs folders, from the directories crate: data for the tables, in a folder named after this
// module, config for the login.
static DIRS: std::sync::OnceLock<directories::ProjectDirs> = std::sync::OnceLock::new();
static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn route() -> Router {
    let dirs = DIRS.get_or_init(|| {
        directories::ProjectDirs::from("market", "femi", "thebestapps")
            .expect("this user has no home folder for the music_songs data")
    });
    let dir = DIR.get_or_init(|| {
        dirs.data_dir().join(
            module_path!()
                .rsplit("::")
                .next()
                .expect("the module path has a name"),
        )
    });
    std::fs::create_dir_all(dir).expect("could not make the music_songs data folder");
    let state: &'static State = STATE.get_or_init(|| {
        let songs = Table::<Song>::open(dir, SONG_BYTES, ()).expect("could not open songs table");
        // The search tables built SEARCH_BUILDERS at a time, each into its own place in a fixed array.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let built: [std::sync::OnceLock<Table<Search>>; 62] =
            std::array::from_fn(|_| std::sync::OnceLock::new());
        std::thread::scope(|scope| {
            for _ in 0..SEARCH_BUILDERS {
                scope.spawn(|| {
                    loop {
                        let table = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&first) = SEARCH_TABLES.get(table) else {
                            break;
                        };
                        let folder = dir.join(first.to_string());
                        std::fs::create_dir_all(&folder).expect("could not make a search folder");
                        let opened = Table::<Search>::open(&folder, SEARCH_BYTES, (&songs, first))
                            .expect("could not open a search table");
                        let _ = built[table].set(opened);
                    }
                });
            }
        });
        let search: [Table<Search>; 62] =
            built.map(|table| table.into_inner().expect("every search table was built"));
        let log = Table::<Log>::open(dir, LOG_BYTES, ()).expect("could not open log table");
        let like = Table::<Like>::open(dir, LIKE_BYTES, &songs).expect("could not open like table");
        // A missing or empty username file gets 32 random hex characters, saved for the next start:
        // hex, so a link can carry it.
        std::fs::create_dir_all(dirs.config_dir())
            .expect("could not make the music_songs config folder");
        let username: [u8; 32] = match std::fs::read(dirs.config_dir().join("username")) {
            Ok(saved) if !saved.is_empty() => saved
                .try_into()
                .expect("the username file is 32 bytes: the name, then zeros"),
            _ => {
                let mut made = [0u8; 32];
                uuid::Uuid::new_v4().simple().encode_lower(&mut made);
                std::fs::write(dirs.config_dir().join("username"), made)
                    .expect("could not write a new username file");
                made
            }
        };
        State {
            songs,
            search,
            log: std::sync::Mutex::new(log),
            like: std::sync::Mutex::new(like),
            username,
            config: dirs.config_dir(),
            dir,
        }
    });

    Router::new()
        .route("/api/music-songs", axum::routing::get(get_index))
        .route("/api/music-songs/player", axum::routing::get(get_player))
        .route("/api/music-songs/search", axum::routing::get(get_search))
        .route("/api/music-songs/list", axum::routing::get(get_list))
        .route("/api/music-songs/song/{id}", axum::routing::get(get_song))
        .route("/api/music-songs/like/{id}", axum::routing::get(get_like))
        .route(
            "/api/music-songs/rate/{song}/{rating}",
            axum::routing::post(post_like),
        )
        .route("/api/music-songs/log", axum::routing::post(post_log))
        .route("/api/music-songs/file/{name}", axum::routing::get(get_file))
        .route_layer(axum::middleware::from_fn_with_state(state, log_request))
        .with_state(state)
}

async fn get_index(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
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

async fn get_player(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let source = tokio::fs::read_to_string(PLAYER).await.map_err(|_| {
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

async fn get_search(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<SearchQuery>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    query.valid()?;
    let prefix = std::array::from_fn::<u8, 55, _>(|index| {
        query.q.as_bytes().get(index).copied().unwrap_or(0)
    });
    let table = state.search_table(prefix[0])?;
    let matches = table
        .binary_filter64(|first| first.text.cmp(&prefix))
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Songs couldn't be searched. The server couldn't read its search index. Try again in a moment.",
            )
        })?;
    let slice = matches.as_slice();
    let start = query.skip.min(slice.len());
    let end = (start + PAGE).min(slice.len());
    let body = Body::from(slice[start..end].as_bytes());
    let mut builder = Response::builder().header(header::CONTENT_TYPE, "application/octet-stream");
    if end < slice.len() {
        builder = builder.header("more", "true");
    }
    let response = builder.body(body).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Songs couldn't be shown. The server couldn't build its answer. Try again in a moment.",
        )
    })?;
    Ok(response)
}

async fn get_list(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<ListQuery>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let songs = state.songs.records().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Songs couldn't be loaded. The server couldn't read its song list. Try again in a moment.",
        )
    })?;
    let start = query.skip.min(songs.len());
    let end = (start + PAGE).min(songs.len());
    let body = Body::from(songs[start..end].as_bytes());
    let mut builder = Response::builder().header(header::CONTENT_TYPE, "application/octet-stream");
    if end < songs.len() {
        builder = builder.header("more", "true");
    }
    let response = builder.body(body).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Songs couldn't be shown. The server couldn't build its answer. Try again in a moment.",
        )
    })?;
    Ok(response)
}

async fn get_song(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Path(id): Path<u64>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let song = state
        .songs
        .id(id)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Songs couldn't be loaded. The server couldn't read its song list. Try again in a moment.",
            )
        })?
        .ok_or((StatusCode::NOT_FOUND, "This song wasn't found. It may have been removed. Search again to see the current songs."))?;
    let body = Body::from(song.as_bytes());
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(body)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Songs couldn't be shown. The server couldn't build its answer. Try again in a moment.",
            )
        })?;
    Ok(response)
}

async fn get_like(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Path(id): Path<u64>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let like = state.like.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The rating couldn't be saved. An earlier failure left the server's ratings locked. Restart the server, then rate again.",
        )
    })?;
    let row = like
        .id(id)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The rating couldn't be loaded. The server couldn't read its ratings. Try again in a moment.",
            )
        })?
        .ok_or((StatusCode::NOT_FOUND, "This song wasn't found. It may have been removed. Search again to see the current songs."))?;
    let rating = usize::from(row.rating);
    let body = Body::from(&RATINGS[rating..=rating]);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(body)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Songs couldn't be shown. The server couldn't build its answer. Try again in a moment.",
            )
        })?;
    Ok(response)
}

async fn get_file(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Path(name): Path<String>,
    Query(query): Query<FileQuery>,
    request: Request,
) -> Result<Response, AppError> {
    // A song link carries the key, since the audio player cannot send a login; any other request needs the login.
    if query.key.is_some() {
        query.valid(state)?;
    } else {
        state.authorize(&auth).await?;
    }
    if name.contains('/') || name.contains("..") {
        return Err(AppError::Status(
            StatusCode::BAD_REQUEST,
            "This file can't be opened. Its name has / or .. in it. Open the song from the songs list instead.",
        ));
    }
    let file = state.dir.join("files").join(name);
    let Ok(served) = tower_http::services::ServeFile::new(file)
        .oneshot(request)
        .await;
    let (parts, file_body) = served.into_parts();
    let body = Body::new(file_body);
    Ok(Response::from_parts(parts, body))
}

async fn post_like(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Path((song, rating)): Path<(u64, u8)>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let mut row = Like::new_zeroed();
    row.song = song;
    row.rating = rating;
    let mut like = state.like.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The rating couldn't be saved. An earlier failure left the server's ratings locked. Restart the server, then rate again.",
        )
    })?;
    like.set(song, &mut row).map_err(|error| match error {
        TableError::Missing(_) => (StatusCode::NOT_FOUND, "This song wasn't found. It may have been removed. Search again to see the current songs."),
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The rating couldn't be saved. The server couldn't write it. Try again in a moment.",
        ),
    })?;
    let body = Body::empty();
    Ok(Response::new(body))
}

async fn post_log(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: axum::body::Bytes,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    // The screen's Log row; the server writes over the fields it owns: time, who, ip and status.
    let mut row = Log::read_from_bytes(&posted).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "The event wasn't logged. It wasn't one 640-byte Log row. Send one whole Log row.",
        )
    })?;
    if !(Log::KIND_OPENED..=Log::KIND_RATED).contains(&row.kind)
        && row.kind != Log::KIND_OPENED_PLAYER
    {
        return Err(AppError::Status(
            StatusCode::UNPROCESSABLE_ENTITY,
            "The event wasn't logged. Its kind isn't a screen event kind. Use one of the frontend KIND_ consts.",
        ));
    }
    row.time = chrono::Utc::now().timestamp_millis();
    row.status = 200;
    row.who = state.username;
    row.ip = State::ip(address);
    let mut log = state.log.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The event wasn't logged. An earlier failure left the server's log locked. Restart the server.",
        )
    })?;
    log.append(&mut row).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The event wasn't logged. The server couldn't write it. Try again in a moment.",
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
    let route = path.split('/').nth(3);
    let third = path.split('/').nth(4);
    let file_id = third.and_then(|name| name.split('.').next());
    // What the request is, the song its path names, and the size of one row its answer holds (0 for no rows).
    let (kind, song, row_bytes) = match route {
        Some("search") => (Log::KIND_SEARCH, None, size_of::<Search>()),
        Some("list") => (Log::KIND_SEARCH, None, size_of::<Song>()),
        Some("file") if path.ends_with(".mp3") => (Log::KIND_AUDIO, file_id, 0),
        Some("file") => (Log::KIND_IMAGE, file_id, 0),
        Some("rate") => (Log::KIND_RATE, third, 0),
        Some("log") => (Log::KIND_EVENT, None, 0),
        Some("song") => (Log::KIND_SONG, third, 0),
        Some("like") => (Log::KIND_LIKE, third, 0),
        _ => (Log::KIND_PAGE, third, 0),
    };
    row.kind = kind;
    row.song = song.and_then(|id| id.parse().ok()).unwrap_or(0);
    // A file link's query is its key, which the log never holds.
    let query = match row.kind {
        Log::KIND_IMAGE | Log::KIND_AUDIO => &[],
        _ => request.uri().query().unwrap_or("").as_bytes(),
    };
    let length = query.len().min(row.query.len());
    row.query[..length].copy_from_slice(&query[..length]);
    row.ip = State::ip(address);
    row.who = state.username;
    let response = next.run(request).await;
    row.status = response.status().as_u16();
    row.results = axum::body::HttpBody::size_hint(response.body())
        .exact()
        .and_then(|bytes| (bytes as usize).checked_div(row_bytes))
        .unwrap_or(0) as u32;
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::warn!("the music songs log table is poisoned"))
        .map(|mut log| {
            log.append(&mut row).inspect_err(
                |error| tracing::warn!(%error, "a music songs request is not in the log"),
            )
        });
    response
}
