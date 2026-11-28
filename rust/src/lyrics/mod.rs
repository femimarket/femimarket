use crate::core::table::{Row, Table};
use crate::lyrics::blob::language::Language;
use crate::lyrics::blob::writing::Line;
use crate::lyrics::blob::log::Log;
use crate::lyrics::blob::upload::Upload;
use crate::lyrics::blob::writing::Part;
use crate::lyrics::blob::writing::Phrase;
use crate::lyrics::blob::writing::Section;
use crate::lyrics::blob::word::Word;
use crate::lyrics::blob::writing::Writing;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, Request};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::TypedHeader;
use axum_extra::headers::{ETag, IfMatch};
use axum_extra::typed_header::TypedHeaderRejection;
use std::os::unix::fs::FileExt;
use tower::ServiceExt;
use zerocopy::{FromBytes, FromZeros, IntoBytes};

pub mod blob;

pub struct State {
    // The language table: filled from the BCP 47 and CLDR files when it opens, only read after, so it needs no lock.
    pub languages: Table<Language>,
    // The word table: every distinct word and language it was written in.
    pub words: std::sync::Mutex<Table<Word>>,
    // The writing table: each row holds the writing whole, its sections, lines, words and phrases inside it.
    pub writings: std::sync::Mutex<Table<Writing>>,
    // The log table: one row per request, appended when it is answered.
    pub log: std::sync::Mutex<Table<Log>>,
    // The upload table: one row per uploaded file, which pieces of it have arrived; its bytes are files/{name}.
    pub uploads: std::sync::Mutex<Table<Upload>>,
    // The files folder: each uploaded file by the name its device gave it.
    pub files: std::path::PathBuf,
}

impl State {
    // The version as a quoted tag, "5": written on the stack, then copied once into the header the reply owns. A quote,
    // digits and a quote are always a valid header, and the biggest u64 has 20 digits, so 22 bytes always hold it.
    fn version_header(version: u64) -> HeaderValue {
        let mut text = [0u8; 22];
        let mut rest = &mut text[..];
        let _ = std::io::Write::write_fmt(&mut rest, format_args!("\"{version}\""));
        let left = rest.len();
        HeaderValue::from_bytes(&text[..text.len() - left])
            .expect("a quoted number is a valid header")
    }

    // Whether a change may go ahead: when no If-Match came, or the one that came matches `version` as the quoted tag
    // the server sends, "5". An If-Match that is not a valid tag, such as an old unquoted 5, matches nothing. The tag
    // is written in a small array on the stack, so nothing is allocated.
    fn version_matches(
        if_match: &Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
        version: u64,
    ) -> bool {
        let Ok(if_match) = if_match else {
            return false;
        };
        let Some(TypedHeader(if_match)) = if_match else {
            return true;
        };
        // A request without If-Match decodes to an empty one, not to none: it asks for no check.
        let none_sent =
            <IfMatch as axum_extra::headers::Header>::decode(&mut std::iter::empty()).ok();
        if none_sent.as_ref() == Some(if_match) {
            return true;
        }
        let mut text = [0u8; 22];
        let mut rest = &mut text[..];
        let written = std::io::Write::write_fmt(&mut rest, format_args!("\"{version}\"")).is_ok();
        let left = rest.len();
        let used = text.len() - left;
        // SAFETY: the tag below points into `text` only until this function returns: `current` is compared and dropped
        // here, and nothing it is given keeps a copy.
        let tag: &'static [u8] =
            unsafe { std::mem::transmute::<&[u8], &'static [u8]>(&text[..used]) };
        let current = HeaderValue::from_maybe_shared(Bytes::from_static(tag))
            .ok()
            .and_then(|value| {
                <ETag as axum_extra::headers::Header>::decode(&mut std::iter::once(&value)).ok()
            });
        written && current.is_some_and(|current| if_match.precondition_passes(&current))
    }

    // The Basic login a request sent, checked against the authbasic file, read on every request so a new line works
    // at once.
    fn authorise(&self, headers: &HeaderMap) -> Result<(), (StatusCode, &'static str)> {
        let refused = (StatusCode::UNAUTHORIZED, "Log in to see your writings.");
        let encoded = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Basic "))
            .ok_or(refused)?;
        let mut decoded = [0u8; 256];
        let length = base64::Engine::decode_slice(
            &base64::engine::general_purpose::STANDARD,
            encoded,
            &mut decoded,
        )
        .map_err(|_| refused)?;
        let (name, password) = std::str::from_utf8(&decoded[..length])
            .ok()
            .and_then(|sent| sent.split_once(':'))
            .ok_or(refused)?;
        let mut logins = [0u8; 16 * 1024];
        let mut held = 0;
        let mut file = std::fs::File::open(&*crate::core::dirs::AUTHBASIC).map_err(|_| refused)?;
        while let Ok(read @ 1..) = std::io::Read::read(&mut file, &mut logins[held..]) {
            held += read;
        }
        let logins = std::str::from_utf8(&logins[..held]).map_err(|_| refused)?;
        if !logins
            .lines()
            .any(|line| line.split_once(' ') == Some((name, password)))
        {
            return Err(refused);
        }
        Ok(())
    }
}

static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

const LANGUAGE_BYTES: u64 = 256 * 20_000;
const WORD_BYTES: u64 = 192 * 200_000;
const WRITING_BYTES: u64 = size_of::<Writing>() as u64 * 20_000;
// Sparse: the file takes only the rows written.
const LOG_BYTES: u64 = size_of::<Log>() as u64 * 10_000_000;
// The upload table: 20,000 files.
const UPLOAD_BYTES: u64 = size_of::<Upload>() as u64 * 20_000;
// A piece of a file: what one upload request carries, and the most of a file in memory at once.
pub const PIECE_BYTES: u64 = 1024 * 1024;

// The most a request's body may hold: axum's own default, 2 MiB.
const BODY_BYTES: usize = 2 * 1024 * 1024;

pub fn route() -> Router {
    let dirs = &*crate::core::dirs::DIRS;
    let dir = dirs.data_dir().join("lyrics");
    std::fs::create_dir_all(&dir).expect("could not make the lyrics data folder");
    std::fs::create_dir_all(dirs.config_dir()).expect("could not make the config folder");
    let files = dir.join("files");
    std::fs::create_dir_all(&files).expect("could not make the lyrics files folder");
    let state: &'static State = STATE.get_or_init(|| State {
        languages: Table::<Language>::open(&dir, LANGUAGE_BYTES, ())
            .expect("could not open the language table"),
        words: std::sync::Mutex::new(
            Table::<Word>::open(&dir, WORD_BYTES, ()).expect("could not open the word table"),
        ),
        writings: std::sync::Mutex::new(
            Table::<Writing>::open(&dir, WRITING_BYTES, ())
                .expect("could not open the writing table"),
        ),
        log: std::sync::Mutex::new(
            Table::<Log>::open(&dir, LOG_BYTES, ()).expect("could not open the log table"),
        ),
        uploads: std::sync::Mutex::new(
            Table::<Upload>::open(&dir, UPLOAD_BYTES, ()).expect("could not open the upload table"),
        ),
        files,
    });
    Router::new()
        .route("/lyrics.hcl", axum::routing::get(get_file))
        // Each file by name, not /lyrics/{file}: a page address such as /lyrics/sync matches nothing here and falls
        // through to the app's index.html, as a single-page app's history fallback serves every page address.
        .route("/lyrics/write.hcl", axum::routing::get(get_file))
        .route("/lyrics/language.hcl", axum::routing::get(get_file))
        .route("/lyrics/line.hcl", axum::routing::get(get_file))
        .route("/lyrics/time.hcl", axum::routing::get(get_file))
        .route("/lyrics/sync.hcl", axum::routing::get(get_file))
        .route("/lyrics/newsreader.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_naskh_arabic.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_hebrew.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_devanagari.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_bengali.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_tamil.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_ethiopic.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_thai.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_georgian.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_armenian.ttf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_sc.otf", axum::routing::get(get_file))
        .route("/lyrics/noto_serif_kr.otf", axum::routing::get(get_file))
        .route(
            "/api/lyrics/writings",
            axum::routing::get(get_writings).post(post_writings),
        )
        .route(
            "/api/lyrics/writings/{id}/sections",
            axum::routing::get(get_sections).post(post_sections),
        )
        .route(
            "/api/lyrics/writings/{id}/lines",
            axum::routing::get(get_lines).post(post_lines),
        )
        .route(
            "/api/lyrics/writings/{id}/parts",
            axum::routing::get(get_parts).post(post_parts),
        )
        .route(
            "/api/lyrics/writings/{id}/phrases",
            axum::routing::get(get_phrases).post(post_phrases),
        )
        .route(
            "/api/lyrics/writings/{id}/notes",
            axum::routing::get(get_notes),
        )
        .route("/api/lyrics/words", axum::routing::post(post_words))
        .route("/api/lyrics/logs", axum::routing::post(post_logs))
        .route("/api/lyrics/uploads", axum::routing::get(get_uploads))
        .route("/api/lyrics/files/{id}", axum::routing::get(get_files))
        .route("/api/lyrics/files/{id}/have", axum::routing::get(get_files_have))
        .route("/api/lyrics/files/{id}/words", axum::routing::post(post_files_words))
        .route("/api/lyrics/files/{id}/sylt", axum::routing::post(post_files_sylt))
        .route("/api/lyrics/files/{id}/{piece}", axum::routing::put(put_files_piece))
        .route("/api/lyrics/languages", axum::routing::get(get_languages))
        .route(
            "/api/lyrics/writings/{id}/point_of_view",
            axum::routing::patch(patch_writings_point_of_view),
        )
        .route(
            "/api/lyrics/writings/{id}/who",
            axum::routing::patch(patch_writings_who),
        )
        .route(
            "/api/lyrics/writings/{id}/when",
            axum::routing::patch(patch_writings_when),
        )
        .route(
            "/api/lyrics/writings/{id}/place",
            axum::routing::patch(patch_writings_place),
        )
        .route(
            "/api/lyrics/writings/{id}/want_direction",
            axum::routing::patch(patch_writings_want_direction),
        )
        .route(
            "/api/lyrics/writings/{id}/want_effect",
            axum::routing::patch(patch_writings_want_effect),
        )
        .route(
            "/api/lyrics/writings/{id}/audience",
            axum::routing::patch(patch_writings_audience),
        )
        .route(
            "/api/lyrics/writings/{id}/insight",
            axum::routing::patch(patch_writings_insight),
        )
        .route(
            "/api/lyrics/writings/{id}/response",
            axum::routing::patch(patch_writings_response),
        )
        .route(
            "/api/lyrics/writings/{id}/tone",
            axum::routing::patch(patch_writings_tone),
        )
        .route(
            "/api/lyrics/writings/{id}/removed",
            axum::routing::patch(patch_writings_removed),
        )
        .route(
            "/api/lyrics/writings/{id}/title",
            axum::routing::patch(patch_writings_title),
        )
        .route(
            "/api/lyrics/writings/{id}/message",
            axum::routing::patch(patch_writings_message),
        )
        .route(
            "/api/lyrics/writings/{id}/sections",
            axum::routing::patch(patch_writings_sections),
        )
        .route(
            "/api/lyrics/writings/{id}/lines",
            axum::routing::patch(patch_writings_lines),
        )
        .route(
            "/api/lyrics/writings/{id}/parts",
            axum::routing::patch(patch_writings_parts),
        )
        .route(
            "/api/lyrics/writings/{id}/phrases",
            axum::routing::patch(patch_writings_phrases),
        )
        .route(
            "/api/lyrics/writings/{id}/sections/{slot}/job",
            axum::routing::patch(patch_sections_job),
        )
        .route(
            "/api/lyrics/writings/{id}/sections/{slot}/stability",
            axum::routing::patch(patch_sections_stability),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/senses",
            axum::routing::patch(patch_lines_senses),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/new_bit",
            axum::routing::patch(patch_lines_new_bit),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/task_direction",
            axum::routing::patch(patch_lines_task_direction),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/task_effect",
            axum::routing::patch(patch_lines_task_effect),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/obstacle",
            axum::routing::patch(patch_lines_obstacle),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/subtext",
            axum::routing::patch(patch_lines_subtext),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/who",
            axum::routing::patch(patch_lines_who),
        )
        .route(
            "/api/lyrics/writings/{id}/senses",
            axum::routing::patch(patch_writings_senses),
        )
        .route(
            "/api/lyrics/writings/{id}/jobs",
            axum::routing::patch(patch_writings_jobs),
        )
        .route(
            "/api/lyrics/writings/{id}/stability",
            axum::routing::patch(patch_writings_stability),
        )
        .route(
            "/api/lyrics/writings/{id}/language",
            axum::routing::patch(patch_writings_language),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/text",
            axum::routing::patch(patch_lines_text),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/note",
            axum::routing::patch(patch_lines_note),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/underline",
            axum::routing::patch(patch_lines_underline),
        )
        .route(
            "/api/lyrics/writings/{id}/lines/{slot}/language",
            axum::routing::patch(patch_lines_language),
        )
        .route(
            "/api/lyrics/writings/{id}/parts/{slot}/start_ms",
            axum::routing::patch(patch_parts_start_ms),
        )
        .route(
            "/api/lyrics/writings/{id}/parts/{slot}/end_ms",
            axum::routing::patch(patch_parts_end_ms),
        )
        .route(
            "/api/lyrics/writings/{id}/parts/{slot}/language",
            axum::routing::patch(patch_parts_language),
        )
        .route(
            "/api/lyrics/writings/{id}/phrases/{slot}/removed",
            axum::routing::patch(patch_phrases_removed),
        )
        // A lyrics address asked with a method it does not take, such as DELETE: axum's 405, with its Allow header, and
        // a row in the log table.
        .method_not_allowed_fallback(
            |axum::extract::State(state): axum::extract::State<&'static State>,
             axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<
                std::net::SocketAddr,
            >,
             request: Request| async move {
                let mut row = Log::new_zeroed();
                row.time = chrono::Utc::now().timestamp_millis();
                row.side = Log::SIDE_SERVER;
                row.event = Log::EVENT_REQUEST;
                row.level = Log::LEVEL_WARN;
                row.status = StatusCode::METHOD_NOT_ALLOWED.as_u16();
                row.reason = Log::REASON_WRONG_METHOD;
                row.route = Log::ROUTE_OTHER;
                row.method = match *request.method() {
                    axum::http::Method::GET => Log::METHOD_GET,
                    axum::http::Method::POST => Log::METHOD_POST,
                    axum::http::Method::PATCH => Log::METHOD_PATCH,
                    axum::http::Method::PUT => Log::METHOD_PUT,
                    axum::http::Method::DELETE => Log::METHOD_DELETE,
                    axum::http::Method::HEAD => Log::METHOD_HEAD,
                    axum::http::Method::OPTIONS => Log::METHOD_OPTIONS,
                    _ => Log::METHOD_OTHER,
                };
                row.ip = match address.ip() {
                    std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
                    std::net::IpAddr::V6(ip) => ip.octets(),
                };
                let _logged = state
                    .log
                    .lock()
                    .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
                    .map(|mut log| {
                        row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
                        log.append(&mut row).inspect_err(
                            |error| tracing::error!(%error, "a lyrics request is not in the log"),
                        )
                    });
                StatusCode::METHOD_NOT_ALLOWED
            },
        )
        // Every lyrics address but a media file, a font such as /lyrics/newsreader.ttf, needs a Basic login the
        // authbasic file holds; anything else is a 401 that asks for one, and its own row in the log table.
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            |axum::extract::State(state): axum::extract::State<&'static State>,
             axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<
                std::net::SocketAddr,
            >,
             matched: axum::extract::MatchedPath,
             request: Request,
             next: axum::middleware::Next| async move {
                let path = request.uri().path();
                // Screens, media and the logs need no login: the app works on the device alone, and every device's
                // logs arrive, as anonymous analytics do. The writings' routes keep the check; the Sync screen asks
                // for the login itself and sends it with each call.
                let media = (path.starts_with("/lyrics/") && !path.ends_with(".hcl"))
                    || path.ends_with(".hcl")
                    || path == "/api/lyrics/logs";
                let login = state.authorise(request.headers());
                let Err((status, text)) = login else {
                    return next.run(request).await;
                };
                if media {
                    return next.run(request).await;
                }
                let mut row = Log::new_zeroed();
                row.time = chrono::Utc::now().timestamp_millis();
                row.side = Log::SIDE_SERVER;
                row.event = Log::EVENT_REQUEST;
                row.level = Log::LEVEL_WARN;
                row.status = status.as_u16();
                row.reason = Log::REASON_NO_LOGIN;
                row.method = match *request.method() {
                    axum::http::Method::GET => Log::METHOD_GET,
                    axum::http::Method::POST => Log::METHOD_POST,
                    axum::http::Method::PATCH => Log::METHOD_PATCH,
                    axum::http::Method::PUT => Log::METHOD_PUT,
                    axum::http::Method::DELETE => Log::METHOD_DELETE,
                    axum::http::Method::HEAD => Log::METHOD_HEAD,
                    axum::http::Method::OPTIONS => Log::METHOD_OPTIONS,
                    _ => Log::METHOD_OTHER,
                };
                row.route = match matched.as_str() {
                    "/lyrics.hcl" => Log::ROUTE_SCREEN,
                    "/lyrics/{file}" => Log::ROUTE_SCREEN,
                    "/api/lyrics/writings" => Log::ROUTE_WRITINGS,
                    "/api/lyrics/words" => Log::ROUTE_WORDS,
                    "/api/lyrics/languages" => Log::ROUTE_LANGUAGES,
                    "/api/lyrics/logs" => Log::ROUTE_LOGS,
                    "/api/lyrics/uploads" => Log::ROUTE_FILE,
                    "/api/lyrics/files/{id}" => Log::ROUTE_FILE,
                    "/api/lyrics/files/{id}/have" => Log::ROUTE_FILE,
                    "/api/lyrics/files/{id}/words" => Log::ROUTE_FILE,
                    "/api/lyrics/files/{id}/sylt" => Log::ROUTE_FILE,
                    "/api/lyrics/files/{id}/{piece}" => Log::ROUTE_FILE,
                    "/api/lyrics/writings/{id}/sections" => Log::ROUTE_SECTIONS,
                    "/api/lyrics/writings/{id}/lines" => Log::ROUTE_LINES,
                    "/api/lyrics/writings/{id}/parts" => Log::ROUTE_PARTS,
                    "/api/lyrics/writings/{id}/phrases" => Log::ROUTE_PHRASES,
                    "/api/lyrics/writings/{id}/notes" => Log::ROUTE_NOTES,
                    "/api/lyrics/writings/{id}/point_of_view" => Log::ROUTE_POINT_OF_VIEW,
                    "/api/lyrics/writings/{id}/who" => Log::ROUTE_WHO,
                    "/api/lyrics/writings/{id}/when" => Log::ROUTE_WHEN,
                    "/api/lyrics/writings/{id}/place" => Log::ROUTE_PLACE,
                    "/api/lyrics/writings/{id}/want_direction" => Log::ROUTE_WANT_DIRECTION,
                    "/api/lyrics/writings/{id}/want_effect" => Log::ROUTE_WANT_EFFECT,
                    "/api/lyrics/writings/{id}/audience" => Log::ROUTE_AUDIENCE,
                    "/api/lyrics/writings/{id}/insight" => Log::ROUTE_INSIGHT,
                    "/api/lyrics/writings/{id}/response" => Log::ROUTE_RESPONSE,
                    "/api/lyrics/writings/{id}/tone" => Log::ROUTE_TONE,
                    "/api/lyrics/writings/{id}/removed" => Log::ROUTE_REMOVED,
                    "/api/lyrics/writings/{id}/title" => Log::ROUTE_TITLE,
                    "/api/lyrics/writings/{id}/message" => Log::ROUTE_MESSAGE,
                    "/api/lyrics/writings/{id}/senses" => Log::ROUTE_SENSES,
                    "/api/lyrics/writings/{id}/jobs" => Log::ROUTE_JOBS,
                    "/api/lyrics/writings/{id}/stability" => Log::ROUTE_STABILITY,
                    "/api/lyrics/writings/{id}/language" => Log::ROUTE_LANGUAGE,
                    "/api/lyrics/writings/{id}/sections/{slot}/job" => Log::ROUTE_SECTION_JOB,
                    "/api/lyrics/writings/{id}/sections/{slot}/stability" => {
                        Log::ROUTE_SECTION_STABILITY
                    }
                    "/api/lyrics/writings/{id}/lines/{slot}/senses" => Log::ROUTE_LINE_SENSES,
                    "/api/lyrics/writings/{id}/lines/{slot}/new_bit" => Log::ROUTE_LINE_NEW_BIT,
                    "/api/lyrics/writings/{id}/lines/{slot}/task_direction" => {
                        Log::ROUTE_LINE_TASK_DIRECTION
                    }
                    "/api/lyrics/writings/{id}/lines/{slot}/task_effect" => {
                        Log::ROUTE_LINE_TASK_EFFECT
                    }
                    "/api/lyrics/writings/{id}/lines/{slot}/obstacle" => Log::ROUTE_LINE_OBSTACLE,
                    "/api/lyrics/writings/{id}/lines/{slot}/subtext" => Log::ROUTE_LINE_SUBTEXT,
                    "/api/lyrics/writings/{id}/lines/{slot}/who" => Log::ROUTE_LINE_WHO,
                    "/api/lyrics/writings/{id}/lines/{slot}/text" => Log::ROUTE_LINE_TEXT,
                    "/api/lyrics/writings/{id}/lines/{slot}/note" => Log::ROUTE_LINE_NOTE,
                    "/api/lyrics/writings/{id}/lines/{slot}/underline" => Log::ROUTE_LINE_UNDERLINE,
                    "/api/lyrics/writings/{id}/lines/{slot}/language" => Log::ROUTE_LINE_LANGUAGE,
                    "/api/lyrics/writings/{id}/parts/{slot}/language" => Log::ROUTE_PART_LANGUAGE,
                    "/api/lyrics/writings/{id}/parts/{slot}/start_ms" => Log::ROUTE_PART_START_MS,
                    "/api/lyrics/writings/{id}/parts/{slot}/end_ms" => Log::ROUTE_PART_END_MS,
                    "/api/lyrics/writings/{id}/phrases/{slot}/removed" => Log::ROUTE_PHRASE_REMOVED,
                    _ => Log::ROUTE_OTHER,
                };
                row.ip = match address.ip() {
                    std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
                    std::net::IpAddr::V6(ip) => ip.octets(),
                };
                match state.log.lock() {
                    Ok(mut log) => {
                        row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
                        if let Err(error) = log.append(&mut row) {
                            tracing::error!(%error, "a refused lyrics login is not in the log");
                        }
                    }
                    Err(_) => tracing::error!("the lyrics log table is poisoned"),
                }
                // No WWW-Authenticate: a browser would answer it with its own login box.
                (status, text).into_response()
            },
        ))
        .with_state(state)
}

// A lyrics file, by the name at the end of its address: a screen, /lyrics.hcl or /lyrics/write.hcl, as the JSON the app
// reads, or a font, /lyrics/noto_serif.ttf, as it is. Both are baked into the server when it is built. The fonts are the
// typefaces the lyrics are set in, all under the SIL Open Font License (fonts/OFL.txt for Newsreader, fonts/NOTO_OFL.txt
// and fonts/NOTO_CJK_OFL.txt for the Noto serifs), each fetched only when a line uses its alphabet. Any other name is not
// sent.
async fn get_file(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request split once: its head read in place, its body read once below.
    let (parts, _) = request.into_parts();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = if parts.uri.path().ends_with(".hcl") {
        Log::ROUTE_SCREEN
    } else {
        Log::ROUTE_FILE
    };
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        // Every file is baked into the server: a screen as the JSON build.rs made from its .hcl, a font as it is.
        // A request points at those bytes: no disk read, no copy, no new memory.
        let name = parts.uri.path().rsplit('/').next().unwrap_or_default();
        let (bytes, kind, cache, etag): (&'static [u8], &'static str, &'static str, &'static [u8]) = match name {
            "lyrics.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_lyrics.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_lyrics.etag"))[..],
            ),
            "write.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_write.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_write.etag"))[..],
            ),
            "language.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_language.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_language.etag"))[..],
            ),
            "line.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_line.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_line.etag"))[..],
            ),
            "time.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_time.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_time.etag"))[..],
            ),
            "sync.hcl" => (
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_sync.json"))[..],
                "application/json",
                "no-cache",
                &include_bytes!(concat!(env!("OUT_DIR"), "/lyrics_sync.etag"))[..],
            ),
            "newsreader.ttf" => (
                &include_bytes!("fonts/newsreader.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif.ttf" => (
                &include_bytes!("fonts/noto_serif.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_naskh_arabic.ttf" => (
                &include_bytes!("fonts/noto_naskh_arabic.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_hebrew.ttf" => (
                &include_bytes!("fonts/noto_serif_hebrew.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_devanagari.ttf" => (
                &include_bytes!("fonts/noto_serif_devanagari.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_bengali.ttf" => (
                &include_bytes!("fonts/noto_serif_bengali.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_tamil.ttf" => (
                &include_bytes!("fonts/noto_serif_tamil.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_ethiopic.ttf" => (
                &include_bytes!("fonts/noto_serif_ethiopic.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_thai.ttf" => (
                &include_bytes!("fonts/noto_serif_thai.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_georgian.ttf" => (
                &include_bytes!("fonts/noto_serif_georgian.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_armenian.ttf" => (
                &include_bytes!("fonts/noto_serif_armenian.ttf")[..],
                "font/ttf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_sc.otf" => (
                &include_bytes!("fonts/noto_serif_sc.otf")[..],
                "font/otf",
                "max-age=31536000",
                &[],
            ),
            "noto_serif_kr.otf" => (
                &include_bytes!("fonts/noto_serif_kr.otf")[..],
                "font/otf",
                "max-age=31536000",
                &[],
            ),
            _ => {
                row.reason = Log::REASON_NO_FILE;
                return Err((StatusCode::NOT_FOUND, "there is no such file"));
            }
        };
        // A screen the device already holds, by the tag it sends back, is answered 304 with no body.
        if !etag.is_empty() && parts.headers.get(header::IF_NONE_MATCH).is_some_and(|held| held.as_bytes() == etag) {
            let body = Body::empty();
            let response = Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, HeaderValue::from_static(std::str::from_utf8(etag).expect("a hex tag is ASCII")))
                .header(header::CACHE_CONTROL, cache)
                .body(body)
                .map_err(|_| {
                    row.reason = Log::REASON_NOT_SENT;
                    (StatusCode::INTERNAL_SERVER_ERROR, "the file could not be sent")
                })?;
            return Ok(response);
        }
        row.bytes = bytes.len() as u64;
        let body = Body::from(Bytes::from_static(bytes));
        let mut response = Response::builder()
            .header(header::CONTENT_TYPE, kind)
            .header(header::CACHE_CONTROL, cache);
        if !etag.is_empty() {
            response = response.header(header::ETAG, HeaderValue::from_static(std::str::from_utf8(etag).expect("a hex tag is ASCII")));
        }
        let response = response
            .body(body)
            .map_err(|_| {
                row.reason = Log::REASON_NOT_SENT;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the file could not be sent",
                )
            })?;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

#[derive(serde::Deserialize)]
pub struct WritingsQuery {
    // The one writing asked for, by its id; none for every writing not removed, newest first.
    id: Option<u64>,
    // How many rows to skip, for a page; 0 when not given.
    skip: Option<usize>,
    // How many rows to send at most, for a page: 20 when not given, and never more than 20, as a row is 231 KB.
    take: Option<usize>,
    // Only the writings changed at this second or later, removed ones too, for a device that holds a copy of the
    // rest; none for every writing.
    since: Option<u64>,
}

// Writing rows, whole, one frame each pointing into the map: the one asked for by id, else every one changed since
// the second given, else every one not removed, in table order, a page at a time: skip rows skipped, take rows at
// most, 20 at most.
async fn get_writings(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    asked: Result<Query<WritingsQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_WRITINGS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Query(query) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let wanted = query.id;
        let since = query.since;
        row.since = since.unwrap_or(0);
        row.skip = u32::try_from(query.skip.unwrap_or(0)).unwrap_or(u32::MAX);
        // The page's rows are picked first, so the answer carries its length: a HEAD tells a device how much a
        // sync will fetch before it starts.
        let page: Vec<&'static Writing> = writings
            .iter()
            .filter(move |writing| match (wanted, since) {
                (Some(id), _) => writing.id == id,
                (None, Some(since)) => writing.changed >= since,
                (None, None) => writing.removed == Writing::REMOVED_NO,
            })
            .skip(query.skip.unwrap_or(0))
            .take(query.take.unwrap_or(20).min(20))
            .collect();
        let length = page.len() * size_of::<Writing>();
        // X-Total-Count: how many rows match in all, pages aside, as paged REST APIs tell a client the whole.
        let total = writings
            .iter()
            .filter(|writing| match (wanted, since) {
                (Some(id), _) => writing.id == id,
                (None, Some(since)) => writing.changed >= since,
                (None, None) => writing.removed == Writing::REMOVED_NO,
            })
            .count();
        let rows = futures::stream::iter(page.into_iter().map(|writing| {
            Ok::<Bytes, std::convert::Infallible>(Bytes::from_static(writing.as_bytes()))
        }));
        let body = Body::from_stream(rows);
        let mut response = Response::new(body);
        response.headers_mut().insert(header::CONTENT_LENGTH, HeaderValue::from(length));
        response.headers_mut().insert(HeaderName::from_static("x-total-count"), HeaderValue::from(total));
        // One writing asked for: its version goes along, for the If-Match of changes made from this read.
        if let Some(writing) =
            wanted.and_then(|id| writings.get((id as usize).wrapping_sub(1)))
        {
            response
                .headers_mut()
                .insert(header::ETAG, State::version_header(writing.version));
            row.version = writing.version;
        row.writing = writing.id;
        }
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writing `id`'s sections in use, in reading order, as Section rows: the slice of its row they sit in, pointed at.
async fn get_sections(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_SECTIONS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .section_slots
            .get(..writing.sections as usize)
            .ok_or_else(|| {
                row.reason = Log::REASON_MORE_THAN_SLOTS;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing has more sections than slots",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writing `id`'s lines in use, in reading order, as Line rows: the slice of its row they sit in, pointed at.
async fn get_lines(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_LINES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .line_slots
            .get(..writing.lines as usize)
            .ok_or_else(|| {
                row.reason = Log::REASON_MORE_THAN_SLOTS;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing has more lines than slots",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writing `id`'s notes, one for each line in use, in reading order, as Note rows: the slice of its row they sit
// in, pointed at.
async fn get_notes(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_NOTES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .note_slots
            .get(..writing.lines as usize)
            .ok_or_else(|| {
                row.reason = Log::REASON_MORE_THAN_SLOTS;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing has more lines than slots",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writing `id`'s parts in use, in reading order, as Part rows: the slice of its row they sit in, pointed at.
async fn get_parts(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_PARTS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .part_slots
            .get(..writing.parts as usize)
            .ok_or_else(|| {
                row.reason = Log::REASON_MORE_THAN_SLOTS;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing has more parts than slots",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writing `id`'s phrases in use, in reading order, as Phrase rows: the slice of its row they sit in, pointed at.
async fn get_phrases(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_PHRASES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .phrase_slots
            .get(..writing.phrases as usize)
            .ok_or_else(|| {
                row.reason = Log::REASON_MORE_THAN_SLOTS;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing has more phrases than slots",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

#[derive(serde::Deserialize)]
pub struct LanguagesQuery {
    // The one language asked for.
    id: Option<u64>,
    // The tag of the one language asked for, such as en.
    tag: Option<String>,
    // What was typed into the search.
    search: Option<String>,
    // How many rows to skip, for a page; 0 when not given.
    skip: Option<usize>,
    // How many rows to send at most, for a page: 100 when not given, and never more than 100.
    take: Option<usize>,
}

// Languages, as Language rows, one frame each pointing into the map; the table is in English-name order. With an
// id: that one. With a tag: the one with it. With a search: the ones whose English or own name has a word starting with it, or whose tag is it.
// Else every language. The last two are a page: skip rows skipped, take rows at most, 100 at most.
async fn get_languages(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    asked: Result<Query<LanguagesQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_LANGUAGES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Query(query) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        row.skip = u32::try_from(query.skip.unwrap_or(0)).unwrap_or(u32::MAX);
        let languages = state.languages.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the languages could not be read",
            )
        })?;
        if let Some(id) = query.id {
            let language = id
                .checked_sub(1)
                .and_then(|index| languages.get(index as usize))
                .ok_or_else(|| {
                    row.reason = Log::REASON_NO_LANGUAGE;
                    (StatusCode::NOT_FOUND, "there is no language with that id")
                })?;
            let bytes = Bytes::from_static(language.as_bytes());
            row.bytes = bytes.len() as u64;
            let body = Body::from(bytes);
            let response = Response::new(body);
            return Ok(response);
        }
        let search = query.search.unwrap_or_default();
        let tag_wanted = query.tag.unwrap_or_default();
        let rows = futures::stream::iter(
            languages
                .iter()
                .filter(move |language| {
                    let wanted = search.trim();
                    (tag_wanted.is_empty()
                        || std::str::from_utf8(&language.tag)
                            .unwrap_or("")
                            .trim_end_matches('\0')
                            .eq_ignore_ascii_case(tag_wanted.trim()))
                        && (wanted.is_empty() || {
                            let tag = std::str::from_utf8(&language.tag)
                                .unwrap_or("")
                                .trim_end_matches('\0');
                            tag.chars()
                                .flat_map(char::to_lowercase)
                                .eq(wanted.chars().flat_map(char::to_lowercase))
                                || [&language.english[..], &language.own[..]]
                                    .iter()
                                    .any(|name| {
                                        std::str::from_utf8(name)
                                            .unwrap_or("")
                                            .trim_end_matches('\0')
                                            .split(|letter: char| !letter.is_alphanumeric())
                                            .any(|word| {
                                                let mut letters =
                                                    word.chars().flat_map(char::to_lowercase);
                                                wanted
                                                    .chars()
                                                    .flat_map(char::to_lowercase)
                                                    .all(|letter| letters.next() == Some(letter))
                                            })
                                    })
                        })
                })
                .skip(query.skip.unwrap_or(0))
                .take(query.take.unwrap_or(100).min(100))
                .map(|language| {
                    Ok::<Bytes, std::convert::Infallible>(Bytes::from_static(language.as_bytes()))
                }),
        );
        let body = Body::from_stream(rows);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// The Writing row sent, whole, added after the last: with the id it carries, else the next row's number; its slots
// as sent, so a new writing comes empty. Answers the row as it now sits.
async fn post_writings(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_WRITINGS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        let mut writing = Writing::read_from_bytes(&sent).map_err(|_| {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            (
                StatusCode::BAD_REQUEST,
                "the body is not one whole Writing row",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let held = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The id is the row the table gives the writing here, its place from 1, as append answers it; the row made is the
        // answer, so the device learns the id.
        writing.id = held.len() as u64 + 1;
        writing.version = 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing_table.append(&mut writing).map_err(|_| {
            row.reason = Log::REASON_NOT_ADDED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "a writing could not be added",
            )
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .last()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let bytes = Bytes::from_static(writing.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let version = writing.version;
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Adds the Section rows sent, whole, after writing `id`'s sections in use. Answers them where they now sit.
async fn post_sections(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_SECTIONS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        if sent.is_empty() || !sent.len().is_multiple_of(size_of::<Section>()) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((
                StatusCode::BAD_REQUEST,
                "the body is not whole Section rows",
            ));
        }
        let added = sent.len() / size_of::<Section>();
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let first = writing.sections as usize;
        let slots = writing
            .section_slots
            .get_mut(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many sections",
                )
            })?;
        slots.as_mut_bytes().copy_from_slice(&sent);
        writing.sections = (first + added) as u16;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .section_slots
            .get(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_WENT_MISSING;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the sections went missing",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let version = writing.version;
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Adds the Line rows sent, whole, after writing `id`'s lines in use. Answers them where they now sit.
async fn post_lines(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_LINES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        if sent.is_empty() || !sent.len().is_multiple_of(size_of::<Line>()) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((StatusCode::BAD_REQUEST, "the body is not whole Line rows"));
        }
        let added = sent.len() / size_of::<Line>();
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let first = writing.lines as usize;
        let slots = writing
            .line_slots
            .get_mut(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many lines",
                )
            })?;
        slots.as_mut_bytes().copy_from_slice(&sent);
        writing.lines = (first + added) as u16;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .line_slots
            .get(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_WENT_MISSING;
                (StatusCode::INTERNAL_SERVER_ERROR, "the lines went missing")
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let version = writing.version;
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Adds the Part rows sent, whole, after writing `id`'s parts in use. Answers them where they now sit.
async fn post_parts(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_PARTS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        if sent.is_empty() || !sent.len().is_multiple_of(size_of::<Part>()) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((StatusCode::BAD_REQUEST, "the body is not whole Part rows"));
        }
        let added = sent.len() / size_of::<Part>();
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let first = writing.parts as usize;
        let slots = writing
            .part_slots
            .get_mut(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many parts",
                )
            })?;
        slots.as_mut_bytes().copy_from_slice(&sent);
        writing.parts = (first + added) as u16;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .part_slots
            .get(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_WENT_MISSING;
                (StatusCode::INTERNAL_SERVER_ERROR, "the parts went missing")
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let version = writing.version;
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Adds the Phrase rows sent, whole, after writing `id`'s phrases in use. Answers them where they now sit.
async fn post_phrases(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_PHRASES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        if sent.is_empty() || !sent.len().is_multiple_of(size_of::<Phrase>()) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((StatusCode::BAD_REQUEST, "the body is not whole Phrase rows"));
        }
        let added = sent.len() / size_of::<Phrase>();
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let first = writing.phrases as usize;
        let slots = writing
            .phrase_slots
            .get_mut(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many phrases",
                )
            })?;
        slots.as_mut_bytes().copy_from_slice(&sent);
        writing.phrases = (first + added) as u16;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writings could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let writings: &'static [Writing] = unsafe { &*(writings as *const [Writing]) };
        let writing = writings
            .get((id as usize).wrapping_sub(1))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        let rows = writing
            .phrase_slots
            .get(first..first + added)
            .ok_or_else(|| {
                row.reason = Log::REASON_WENT_MISSING;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the phrases went missing",
                )
            })?;
        let bytes = Bytes::from_static(rows.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let version = writing.version;
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// The events the app saw, as whole Log rows one after another, a batch sent from the device's file of them: each kept as
// the app sent it with the server's id, time, side and the caller's address written over its own. A body that is not
// whole Log rows is refused, and the refusal is the one row kept in its place.
async fn post_logs(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    let received = axum::body::to_bytes(request.into_body(), BODY_BYTES).await;
    let reason = if received.is_ok() {
        Log::REASON_NOT_WHOLE_ROWS
    } else {
        Log::REASON_BODY_NOT_READ
    };
    let rows = received
        .ok()
        .filter(|sent| !sent.is_empty() && sent.len() % size_of::<Log>() == 0);
    let ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let time = chrono::Utc::now().timestamp_millis();
    let mut log_table = state
        .log
        .lock()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the log table is locked"))?;
    let mut next = log_table
        .records()
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the logs could not be read",
            )
        })?
        .len() as u64
        + 1;
    let Some(rows) = rows else {
        let mut refusal = Log::new_zeroed();
        refusal.side = Log::SIDE_SERVER;
        refusal.event = Log::EVENT_REQUEST;
        refusal.method = Log::METHOD_POST;
        refusal.route = Log::ROUTE_LOGS;
        refusal.status = StatusCode::BAD_REQUEST.as_u16();
        refusal.reason = reason;
        refusal.level = Log::LEVEL_WARN;
        refusal.ip = ip;
        refusal.time = time;
        refusal.id = next;
        log_table.append(&mut refusal).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "a log could not be added",
            )
        })?;
        return Err((StatusCode::BAD_REQUEST, "the body is not whole Log rows"));
    };
    for sent in rows.chunks_exact(size_of::<Log>()) {
        let mut log = Log::read_from_bytes(sent).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "a log row could not be read",
            )
        })?;
        log.side = Log::SIDE_APP;
        if log.level == 0 {
            log.level = Log::LEVEL_INFO;
        }
        log.ip = ip;
        log.time = time;
        log.id = next;
        next += 1;
        log_table.append(&mut log).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "a log could not be added",
            )
        })?;
    }
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The Word row sent, as the word table holds it: the row already there with its text and language, else the row
// it is added as. Pointed at.
async fn post_words(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_WORDS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let sent = axum::body::to_bytes(received, BODY_BYTES)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        let mut word = Word::read_from_bytes(&sent).map_err(|_| {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            (
                StatusCode::BAD_REQUEST,
                "the body is not one whole Word row",
            )
        })?;
        let mut word_table = state.words.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the word table is locked",
            )
        })?;
        let held = word_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the words could not be read",
                )
            })?
            .iter()
            .position(|row| row.text == word.text && row.language == word.language);
        let id = match held {
            Some(index) => index as u64 + 1,
            None => {
                word.id = word_table
                    .records()
                    .map_err(|_| {
                        row.reason = Log::REASON_UNREADABLE;
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "the words could not be read",
                        )
                    })?
                    .len() as u64
                    + 1;
                word_table.append(&mut word).map_err(|_| {
                    row.reason = Log::REASON_NOT_ADDED;
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "a word could not be added",
                    )
                })?
            }
        };
        let words = word_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the words could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let words: &'static [Word] = unsafe { &*(words as *const [Word]) };
        let word = id
            .checked_sub(1)
            .and_then(|index| words.get(index as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_WENT_MISSING;
                (StatusCode::INTERNAL_SERVER_ERROR, "the word went missing")
            })?;
        let bytes = Bytes::from_static(word.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

#[derive(serde::Deserialize)]
pub struct ByteValue {
    // The field's new value.
    value: u8,
}
#[derive(serde::Deserialize)]
pub struct LongValue {
    // The field's new value.
    value: u64,
}
#[derive(serde::Deserialize)]
pub struct CountValue {
    // The field's new value.
    value: u16,
}
#[derive(serde::Deserialize)]
pub struct NumberValue {
    // The field's new value.
    value: u32,
}
#[derive(serde::Deserialize)]
pub struct TextValue {
    // The field's new value.
    value: String,
}

// Sets point_of_view on writing `id`, and nothing else.
async fn patch_writings_point_of_view(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_POINT_OF_VIEW;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.point_of_view = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets who on writing `id`, and nothing else.
async fn patch_writings_who(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_WHO;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.who = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets when on writing `id`, and nothing else.
async fn patch_writings_when(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_WHEN;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.when = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets place on writing `id`, and nothing else.
async fn patch_writings_place(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PLACE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.place = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets want_direction on writing `id`, and nothing else.
async fn patch_writings_want_direction(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_WANT_DIRECTION;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.want_direction = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets want_effect on writing `id`, and nothing else.
async fn patch_writings_want_effect(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_WANT_EFFECT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.want_effect = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets audience on writing `id`, and nothing else.
async fn patch_writings_audience(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_AUDIENCE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.audience = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets insight on writing `id`, and nothing else.
async fn patch_writings_insight(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_INSIGHT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.insight = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets response on writing `id`, and nothing else.
async fn patch_writings_response(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_RESPONSE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.response = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets tone on writing `id`, and nothing else.
async fn patch_writings_tone(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_TONE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.tone = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets removed on writing `id`, and nothing else.
async fn patch_writings_removed(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_REMOVED;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.removed = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets title on writing `id`, and nothing else: the text, cut where a letter ends when it does not fit.
async fn patch_writings_title(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<TextValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_TITLE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let mut take = change.value.len().min(writing.title.len());
        while !change.value.is_char_boundary(take) {
            take -= 1;
        }
        writing.title = [0; 36];
        writing.title[..take].copy_from_slice(&change.value.as_bytes()[..take]);
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets message on writing `id`, and nothing else: the text, cut where a letter ends when it does not fit.
async fn patch_writings_message(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<TextValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_MESSAGE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let mut take = change.value.len().min(writing.message.len());
        while !change.value.is_char_boundary(take) {
            take -= 1;
        }
        writing.message = [0; 64];
        writing.message[..take].copy_from_slice(&change.value.as_bytes()[..take]);
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets how many sections writing `id` has in use, and nothing else: the slots past that are zeroed, so fewer is how a
// save starts over.
async fn patch_writings_sections(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<CountValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_SECTIONS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let slots = writing
            .section_slots
            .get_mut(change.value as usize..)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many sections",
                )
            })?;
        slots.as_mut_bytes().fill(0);
        writing.sections = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets how many lines writing `id` has in use, and nothing else: the slots past that, and their notes, are zeroed,
// so fewer is how a save starts over.
async fn patch_writings_lines(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<CountValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let slots = writing
            .line_slots
            .get_mut(change.value as usize..)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many lines",
                )
            })?;
        slots.as_mut_bytes().fill(0);
        // A line's note goes with it: slot k of the notes is line k's.
        writing.note_slots[change.value as usize..]
            .as_mut_bytes()
            .fill(0);
        writing.lines = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets how many parts writing `id` has in use, and nothing else: the slots past that are zeroed, so fewer is how a
// save starts over.
async fn patch_writings_parts(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<CountValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PARTS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let slots = writing
            .part_slots
            .get_mut(change.value as usize..)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many parts",
                )
            })?;
        slots.as_mut_bytes().fill(0);
        writing.parts = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets how many phrases writing `id` has in use, and nothing else: the slots past that are zeroed, so fewer is how a
// save starts over.
async fn patch_writings_phrases(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<CountValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PHRASES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let slots = writing
            .phrase_slots
            .get_mut(change.value as usize..)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_ROOM;
                (
                    StatusCode::BAD_REQUEST,
                    "the writing has no room for that many phrases",
                )
            })?;
        slots.as_mut_bytes().fill(0);
        writing.phrases = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets job on section slot `slot` of writing `id`, and nothing else.
async fn patch_sections_job(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_SECTION_JOB;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let section = writing
            .section_slots
            .get_mut(..writing.sections as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_SECTION;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no section in that slot",
                )
            })?;
        section.job = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets stability on section slot `slot` of writing `id`, and nothing else.
async fn patch_sections_stability(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_SECTION_STABILITY;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let section = writing
            .section_slots
            .get_mut(..writing.sections as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_SECTION;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no section in that slot",
                )
            })?;
        section.stability = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets senses on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_senses(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_SENSES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.senses = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets new_bit on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_new_bit(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_NEW_BIT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.new_bit = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets task_direction on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_task_direction(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_TASK_DIRECTION;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.task_direction = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets task_effect on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_task_effect(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_TASK_EFFECT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.task_effect = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets obstacle on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_obstacle(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_OBSTACLE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.obstacle = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets subtext on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_subtext(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_SUBTEXT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.subtext = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets who on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_who(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_WHO;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.who = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets language on part slot `slot` of writing `id`, and nothing else.
async fn patch_parts_language(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<NumberValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PART_LANGUAGE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let part = writing
            .part_slots
            .get_mut(..writing.parts as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_PART;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no part in that slot",
                )
            })?;
        part.language = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets start_ms on part slot `slot` of writing `id`, and nothing else.
async fn patch_parts_start_ms(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<NumberValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let path_again = path.as_ref().map(|Path((id, slot))| Path((*id, *slot))).map_err(|_| ());
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PART_START_MS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let part = writing
            .part_slots
            .get_mut(..writing.parts as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_PART;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no part in that slot",
                )
            })?;
        part.start_ms = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    // The song, if the writing has one, carries the words and their times in its tag: written again now, so the
    // file is never behind the table.
    if answered.is_ok() && let Ok(Path((id, _))) = path_again {
        let _ = post_files_sylt(
            axum::extract::State(state),
            axum::extract::ConnectInfo(address),
            Ok(Path(id)),
        )
        .await;
    }
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets end_ms on part slot `slot` of writing `id`, and nothing else.
async fn patch_parts_end_ms(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<NumberValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let path_again = path.as_ref().map(|Path((id, slot))| Path((*id, *slot))).map_err(|_| ());
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PART_END_MS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let part = writing
            .part_slots
            .get_mut(..writing.parts as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_PART;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no part in that slot",
                )
            })?;
        part.end_ms = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    // The song, if the writing has one, carries the words and their times in its tag: written again now, so the
    // file is never behind the table.
    if answered.is_ok() && let Ok(Path((id, _))) = path_again {
        let _ = post_files_sylt(
            axum::extract::State(state),
            axum::extract::ConnectInfo(address),
            Ok(Path(id)),
        )
        .await;
    }
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets removed on phrase slot `slot` of writing `id`, and nothing else.
async fn patch_phrases_removed(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_PHRASE_REMOVED;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let phrase = writing
            .phrase_slots
            .get_mut(..writing.phrases as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_PHRASE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no phrase in that slot",
                )
            })?;
        phrase.removed = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets senses on writing `id`, and nothing else.
async fn patch_writings_senses(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_SENSES;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.senses = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets jobs on writing `id`, and nothing else.
async fn patch_writings_jobs(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_JOBS;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.jobs = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets stability on writing `id`, and nothing else.
async fn patch_writings_stability(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<ByteValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_STABILITY;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.stability = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets language on writing `id`, and nothing else.
async fn patch_writings_language(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<NumberValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LANGUAGE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a writing")
        })?;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        writing.language = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets text on line slot `slot` of writing `id`, and nothing else: the text, cut where a letter ends when it does
// not fit.
async fn patch_lines_text(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<TextValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_TEXT;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        let mut take = change.value.len().min(line.text.len());
        while !change.value.is_char_boundary(take) {
            take -= 1;
        }
        line.text = [0; 200];
        line.text[..take].copy_from_slice(&change.value.as_bytes()[..take]);
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets the note on line slot `slot` of writing `id`, and nothing else: the text, cut where a letter ends when it
// does not fit.
async fn patch_lines_note(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<TextValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_NOTE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let note = writing
            .note_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        let mut take = change.value.len().min(note.text.len());
        while !change.value.is_char_boundary(take) {
            take -= 1;
        }
        note.text = [0; 256];
        note.text[..take].copy_from_slice(&change.value.as_bytes()[..take]);
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets underline on line slot `slot` of writing `id`, and nothing else: the text, cut where a letter ends when it does
// not fit.
async fn patch_lines_underline(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<TextValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_UNDERLINE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        let mut take = change.value.len().min(line.underline.len());
        while !change.value.is_char_boundary(take) {
            take -= 1;
        }
        line.underline = [0; 32];
        line.underline[..take].copy_from_slice(&change.value.as_bytes()[..take]);
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Sets language on line slot `slot` of writing `id`, and nothing else.
async fn patch_lines_language(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u16)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<NumberValue>, axum::extract::rejection::QueryRejection>,
    if_match: Result<Option<TypedHeader<IfMatch>>, TypedHeaderRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PATCH;
    row.route = Log::ROUTE_LINE_LANGUAGE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, slot)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (
                rejection.status(),
                "the address does not name a writing and a slot",
            )
        })?;
        row.slot = u32::from(slot) + 1;
        let Query(change) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the writing table is locked",
            )
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writings could not be read",
                )
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        row.writing = writing.id;
        // A change made from an older read of the writing is refused: If-Match carries the version that read had.
        if !State::version_matches(&if_match, writing.version) {
            row.reason = Log::REASON_STALE_VERSION;
            return Err((
                StatusCode::PRECONDITION_FAILED,
                "the writing changed since it was read",
            ));
        }
        let line = writing
            .line_slots
            .get_mut(..writing.lines as usize)
            .and_then(|slots| slots.get_mut(slot as usize))
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_LINE;
                (
                    StatusCode::NOT_FOUND,
                    "the writing has no line in that slot",
                )
            })?;
        line.language = change.value;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        let body = Body::empty();
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Every upload, as Upload rows: which file each writing has, under what name, and what the user's file was called. A
// device asks when it syncs, so it keeps each sound under the same name as here.
async fn get_uploads(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let upload_table = state.uploads.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the upload table is locked",
            )
        })?;
        let uploads = upload_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the uploads could not be read",
            )
        })?;
        let bytes = Bytes::copy_from_slice(uploads.as_bytes());
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

#[derive(serde::Deserialize)]
pub struct PieceQuery {
    // The whole file's size in bytes, so the file is made at full size when its first piece arrives.
    of: u64,
    // The name the device keeps the file under, and so the name it is kept under here: a UUID and an allowed ending.
    file: String,
    // The name the user's file had, kept as data.
    #[serde(default)]
    original: String,
}

// Piece `piece` of the file of the writing `id`, written in place `piece` times PIECE_BYTES in files/{file}, the
// name the device gave it; the upload row marks it arrived. A new name for the writing is a new file: the row starts
// again for it and the file it replaces is removed. The row is made, and the file at its full size, when the first piece arrives,
// whichever piece that is, so pieces come in any order and a dropped upload carries on from the pieces still
// missing. The file's path is written on the stack.
async fn put_files_piece(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<(u64, u64)>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<PieceQuery>, axum::extract::rejection::QueryRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // The request's body, read once below.
    let received = request.into_body();
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_PUT;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path((id, piece)) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a piece of a file")
        })?;
        let Query(query) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (rejection.status(), "the query does not say the file's size")
        })?;
        let at = piece * PIECE_BYTES;
        if at >= query.of {
            row.reason = Log::REASON_BAD_ADDRESS;
            return Err((
                StatusCode::BAD_REQUEST,
                "that piece is past the end of the file",
            ));
        }
        if query.of.div_ceil(PIECE_BYTES) > 1024 {
            row.reason = Log::REASON_NO_ROOM;
            return Err((StatusCode::BAD_REQUEST, "the file is over 1 GiB"));
        }
        if id == 0 {
            row.reason = Log::REASON_NO_KEY;
            return Err((StatusCode::BAD_REQUEST, "the file has no writing"));
        }
        // The name is the device's, so it is checked before it is ever part of a path: a UUID as 8-4-4-4-12
        // lowercase hex, a dot, and an ending from the list the app's picker allows.
        let named = query.file.len() > 37
            && query.file.len() <= 48
            && query.file.as_bytes()[..36]
                .iter()
                .enumerate()
                .all(|(at, byte)| match at {
                    8 | 13 | 18 | 23 => *byte == b'-',
                    _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(byte),
                })
            && query.file.as_bytes()[36] == b'.'
            && ["mp3", "m4a", "wav", "ogg", "flac", "aac"].contains(&&query.file[37..]);
        if !named {
            row.reason = Log::REASON_BAD_QUERY;
            return Err((
                StatusCode::BAD_REQUEST,
                "the file's name is not a UUID and an allowed ending",
            ));
        }
        // The writing the sound is for must be held here, as every other address under a writing checks: a sound's
        // row never names a writing that is not there.
        {
            let writing_table = state.writings.lock().map_err(|_| {
                row.reason = Log::REASON_TABLE_LOCKED;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the writing table is locked",
                )
            })?;
            let writing = writing_table
                .records()
                .map_err(|_| {
                    row.reason = Log::REASON_UNREADABLE;
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the writings could not be read",
                    )
                })?
                .get((id as usize).wrapping_sub(1))
                .ok_or_else(|| {
                    row.reason = Log::REASON_NO_WRITING;
                    (StatusCode::NOT_FOUND, "there is no writing with that id")
                })?;
            row.writing = writing.id;
        }
        let sent = axum::body::to_bytes(received, PIECE_BYTES as usize)
            .await
            .map_err(|_| {
                row.reason = Log::REASON_BODY_NOT_READ;
                (StatusCode::PAYLOAD_TOO_LARGE, "the body could not be read")
            })?;
        if sent.len() as u64 != (query.of - at).min(PIECE_BYTES) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((StatusCode::BAD_REQUEST, "the body is not the whole piece"));
        }
        let mut upload_table = state.uploads.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the upload table is locked",
            )
        })?;
        let uploads = upload_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the uploads could not be read",
            )
        })?;
        let position = match uploads.iter().position(|upload| upload.writing == id) {
            Some(position) => position,
            None => {
                let mut upload = Upload::new_zeroed();
                upload.id = uploads.len() as u64 + 1;
                upload.writing = id;
                upload_table.append(&mut upload).map_err(|_| {
                    row.reason = Log::REASON_NOT_ADDED;
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "an upload could not be added",
                    )
                })? as usize
                    - 1
            }
        };
        let upload = upload_table
            .id_mut(position as u64 + 1)
            .ok()
            .flatten()
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_FILE;
                (StatusCode::NOT_FOUND, "there is no upload with that id")
            })?;
        let held = upload.name;
        let held = &held[..held.iter().position(|byte| *byte == 0).unwrap_or(held.len())];
        if held != query.file.as_bytes() {
            if !held.is_empty() {
                let _removed = std::str::from_utf8(held)
                    .ok()
                    .map(|old| std::fs::remove_file(state.files.join(old)));
            }
            upload.size = query.of;
            upload.have = [0u8; 1024];
            upload.name = [0u8; 48];
            upload.name[..query.file.len()].copy_from_slice(query.file.as_bytes());
            let mut end = query.original.len().min(upload.original.len());
            while !query.original.is_char_boundary(end) {
                end -= 1;
            }
            upload.original = [0u8; 128];
            upload.original[..end].copy_from_slice(&query.original.as_bytes()[..end]);
        }
        if upload.size != query.of {
            row.reason = Log::REASON_BAD_QUERY;
            return Err((
                StatusCode::BAD_REQUEST,
                "the file's size is not what its first piece said",
            ));
        }
        let name = query.file.as_str();
        let mut file_path = [0u8; 384];
        let mut cursor = std::io::Cursor::new(&mut file_path[..]);
        std::io::Write::write_fmt(&mut cursor, format_args!("{}/{name}", state.files.display()))
            .map_err(|_| {
                row.reason = Log::REASON_OTHER;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the file's path is too long",
                )
            })?;
        let end = cursor.position() as usize;
        let file_path = std::str::from_utf8(&file_path[..end]).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the file's path is not text",
            )
        })?;
        let file = std::fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .open(file_path)
            .map_err(|_| {
                row.reason = Log::REASON_OTHER;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the file could not be opened",
                )
            })?;
        if file.metadata().map(|data| data.len()).unwrap_or(0) != query.of {
            file.set_len(query.of).map_err(|_| {
                row.reason = Log::REASON_OTHER;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the file could not be sized",
                )
            })?;
        }
        file.write_all_at(&sent, at).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the piece could not be written",
            )
        })?;
        upload.have[piece as usize] = 1;
        upload.changed = chrono::Utc::now().timestamp() as u64;
        upload.materialise();
        row.slot = u32::try_from(piece + 1).unwrap_or(u32::MAX);
        let body = Body::empty();
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

#[derive(serde::Deserialize)]
pub struct HaveQuery {
    // The name the device keeps the file under: with it, only that file's pieces are answered, so the pieces of a
    // file it replaces are never taken for its own.
    #[serde(default)]
    file: String,
}

// Which pieces of the file of the writing `id` have arrived: one byte per piece, 1 once it has, a slice of the
// upload row pointed at; 404 before any piece has, or when the file kept is not the one named.
async fn get_files_have(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    asked: Result<Query<HaveQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a file")
        })?;
        let Query(query) = asked.map_err(|rejection| {
            row.reason = Log::REASON_BAD_QUERY;
            (
                rejection.status(),
                "the query is not one this address takes",
            )
        })?;
        let upload_table = state.uploads.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the upload table is locked",
            )
        })?;
        let uploads = upload_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the uploads could not be read",
            )
        })?;
        // The table lives in STATE for the whole run, so its rows do: pointed at past the lock.
        let uploads: &'static [Upload] = unsafe { &*(uploads as *const [Upload]) };
        let upload = uploads
            .iter()
            .find(|upload| {
                upload.writing == id
                    && (query.file.is_empty()
                        || upload.name[..upload
                            .name
                            .iter()
                            .position(|byte| *byte == 0)
                            .unwrap_or(upload.name.len())]
                            == *query.file.as_bytes())
            })
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_FILE;
                (StatusCode::NOT_FOUND, "there is no upload with that id")
            })?;
        let pieces = upload.size.div_ceil(PIECE_BYTES) as usize;
        let bytes = Bytes::from_static(&upload.have[..pieces]);
        row.bytes = bytes.len() as u64;
        let body = Body::from(bytes);
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// The file of the writing `id`, whole, with ranges for a player, once every piece has arrived: a 0 among the
// row's have bytes is a piece still to come. The file's path is written on the stack.
async fn get_files(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_GET;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a file")
        })?;
        let name = {
            let upload_table = state.uploads.lock().map_err(|_| {
                row.reason = Log::REASON_TABLE_LOCKED;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the upload table is locked",
                )
            })?;
            let uploads = upload_table.records().map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the uploads could not be read",
                )
            })?;
            let upload = uploads
                .iter()
                .find(|upload| upload.writing == id)
                .ok_or_else(|| {
                    row.reason = Log::REASON_NO_FILE;
                    (StatusCode::NOT_FOUND, "there is no upload with that id")
                })?;
            let pieces = upload.size.div_ceil(PIECE_BYTES) as usize;
            if upload.have[..pieces].contains(&0) {
                row.reason = Log::REASON_NOT_WHOLE_ROWS;
                return Err((StatusCode::CONFLICT, "the file has not all arrived yet"));
            }
            row.bytes = upload.size;
            upload.name
        };
        let name = std::str::from_utf8(
            &name[..name.iter().position(|byte| *byte == 0).unwrap_or(name.len())],
        )
        .map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the file's name is not text",
            )
        })?;
        let mut file_path = [0u8; 384];
        let mut cursor = std::io::Cursor::new(&mut file_path[..]);
        std::io::Write::write_fmt(&mut cursor, format_args!("{}/{name}", state.files.display()))
            .map_err(|_| {
                row.reason = Log::REASON_OTHER;
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the file's path is too long",
                )
            })?;
        let end = cursor.position() as usize;
        let file_path = std::str::from_utf8(&file_path[..end]).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the file's path is not text",
            )
        })?;
        let Ok(served) = tower_http::services::ServeFile::new(file_path)
            .oneshot(request)
            .await;
        let (parts, served_body) = served.into_parts();
        let body = Body::new(served_body);
        let response = Response::from_parts(parts, body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Puts the words of the sound of the writing `id` into that writing, from the sound's own tag: timed words
// from its SYLT frame, plain words from its USLT frame. Only a writing with no words yet takes them. PROTOTYPE:
// reads the writing and the file in one request, and allocates while reading the tag.
async fn post_files_words(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a file")
        })?;
        let name = {
            let upload_table = state.uploads.lock().map_err(|_| {
                row.reason = Log::REASON_TABLE_LOCKED;
                (StatusCode::INTERNAL_SERVER_ERROR, "the upload table is locked")
            })?;
            let uploads = upload_table.records().map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (StatusCode::INTERNAL_SERVER_ERROR, "the uploads could not be read")
            })?;
            let upload = uploads.iter().find(|upload| upload.writing == id).ok_or_else(|| {
                row.reason = Log::REASON_NO_FILE;
                (StatusCode::NOT_FOUND, "there is no upload with that id")
            })?;
            let pieces = upload.size.div_ceil(PIECE_BYTES) as usize;
            if upload.have[..pieces].contains(&0) {
                row.reason = Log::REASON_NOT_WHOLE_ROWS;
                return Err((StatusCode::CONFLICT, "the file has not all arrived yet"));
            }
            upload.name
        };
        let name = std::str::from_utf8(
            &name[..name.iter().position(|byte| *byte == 0).unwrap_or(name.len())],
        )
        .map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the file's name is not text",
            )
        })?;
        let mut file_path = [0u8; 384];
        let mut cursor = std::io::Cursor::new(&mut file_path[..]);
        std::io::Write::write_fmt(&mut cursor, format_args!("{}/{name}", state.files.display())).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the file's path is too long")
        })?;
        let end = cursor.position() as usize;
        let file_path = std::str::from_utf8(&file_path[..end]).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the file's path is not text")
        })?;
        let tag = id3::Tag::read_from_path(file_path).map_err(|_| {
            row.reason = Log::REASON_TAG_UNREADABLE;
            (StatusCode::UNPROCESSABLE_ENTITY, "the sound has no tag this server can read")
        })?;
        // Each line as its words, each word with its start and end in ms (0 and 0 when the sound gives no times).
        // A SYLT entry that is only white space with a line break ends a line; an entry with no letters is a word's
        // end mark, not a word; an entry of several words shares its span evenly among them.
        let mut lines: Vec<Vec<(u32, u32, String)>> = Vec::new();
        if let Some(synchronised) = tag.synchronised_lyrics().next() {
            // Times counted in MPEG frames need the frame rate to become milliseconds; this server does not read them.
            if synchronised.timestamp_format != id3::frame::TimestampFormat::Ms {
                row.reason = Log::REASON_TAG_UNREADABLE;
                return Err((StatusCode::UNPROCESSABLE_ENTITY, "the sound's timed words are counted in frames, not milliseconds"));
            }
            for entries in synchronised.content.chunk_by(|(_, text), _| !(text.contains('\n') && text.trim().is_empty())) {
                let mut line = Vec::new();
                for (index, (start, text)) in entries.iter().enumerate() {
                    if text.trim().is_empty() {
                        continue;
                    }
                    let end = match entries.get(index + 1) {
                        Some((next, _)) => *next,
                        None => start + 5_000,
                    };
                    let words: Vec<&str> = text.split_whitespace().collect();
                    let share = end.saturating_sub(*start) / words.len().max(1) as u32;
                    for (position, word) in words.iter().enumerate() {
                        let from = start + share * position as u32;
                        line.push((from, if position + 1 == words.len() { end } else { from + share }, (*word).to_string()));
                    }
                }
                if !line.is_empty() {
                    lines.push(line);
                }
            }
        } else if let Some(plain) = tag.lyrics().next() {
            for text in plain.text.lines() {
                let line: Vec<(u32, u32, String)> = text.split_whitespace().map(|word| (0, 0, word.to_string())).collect();
                if !line.is_empty() {
                    lines.push(line);
                }
            }
        }
        if lines.is_empty() {
            row.reason = Log::REASON_NO_LYRICS;
            return Err((StatusCode::UNPROCESSABLE_ENTITY, "the sound has no words in it"));
        }
        let mut writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (StatusCode::INTERNAL_SERVER_ERROR, "the writing table is locked")
        })?;
        let position = writing_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (StatusCode::INTERNAL_SERVER_ERROR, "the writings could not be read")
            })?
            .get((id as usize).wrapping_sub(1))
            .map(|_| id as usize - 1)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_WRITING;
                (StatusCode::NOT_FOUND, "there is no writing with that id")
            })?;
        let writing = writing_table.id_mut(position as u64 + 1).ok().flatten().ok_or_else(|| {
            row.reason = Log::REASON_NO_WRITING;
            (StatusCode::NOT_FOUND, "there is no writing with that id")
        })?;
        row.writing = writing.id;
        if writing.parts != 0 || writing.lines != 0 {
            row.reason = Log::REASON_HAS_WORDS;
            return Err((StatusCode::CONFLICT, "the writing already has words"));
        }
        let word_count: usize = lines.iter().map(|line| line.len()).sum();
        if lines.len() > writing.line_slots.len() || word_count > writing.part_slots.len() {
            row.reason = Log::REASON_NO_ROOM;
            return Err((StatusCode::BAD_REQUEST, "the writing has no room for that many words"));
        }
        let mut next_part: usize = 0;
        for (line_index, line) in lines.iter().enumerate() {
            let slot = &mut writing.line_slots[line_index];
            *slot = Line::new_zeroed();
            slot.first_part = next_part as u16;
            slot.parts = line.len() as u16;
            slot.language = writing.language;
            let mut written = 0;
            for (position, (_, _, word)) in line.iter().enumerate() {
                let piece = if position == 0 { word.len() } else { word.len() + 1 };
                if written + piece > slot.text.len() {
                    break;
                }
                if position != 0 {
                    slot.text[written] = b' ';
                    written += 1;
                }
                slot.text[written..written + word.len()].copy_from_slice(word.as_bytes());
                written += word.len();
            }
            for (start, end, word) in line {
                let part = &mut writing.part_slots[next_part];
                *part = Part::new_zeroed();
                part.start_ms = *start;
                part.end_ms = *end;
                part.language = writing.language;
                let mut cut = word.len().min(part.text.len());
                while !word.is_char_boundary(cut) {
                    cut -= 1;
                }
                part.text[..cut].copy_from_slice(&word.as_bytes()[..cut]);
                next_part += 1;
            }
        }
        // One part for all the lines: the write page draws lines by their section.
        writing.section_slots[0] = Section::new_zeroed();
        writing.sections = 1;
        writing.lines = lines.len() as u16;
        writing.parts = next_part as u16;
        writing.version += 1;
        writing.changed = chrono::Utc::now().timestamp() as u64;
        writing.materialise();
        let version = writing.version;
        row.slot = next_part as u32;
        let body = Body::empty();
        let mut response = Response::new(body);
        response.headers_mut().insert(header::ETAG, State::version_header(version));
        row.version = version;
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}

// Writes the writing's timed words into the sound of the writing `id` as its SYLT frame, in this app's shape: each word an
// entry at its start and an empty entry at its end, a line break entry after each line. The file grows, so the
// upload row's size follows it. PROTOTYPE: reads the writing and writes the file in one request, and allocates.
async fn post_files_sylt(
    axum::extract::State(state): axum::extract::State<&'static State>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    path: Result<Path<u64>, axum::extract::rejection::PathRejection>,
) -> Result<Response, (StatusCode, &'static str)> {
    // This request's row in the log table: filled in as it goes, written when it is answered.
    let started = std::time::Instant::now();
    let mut row = Log::new_zeroed();
    row.time = chrono::Utc::now().timestamp_millis();
    row.side = Log::SIDE_SERVER;
    row.event = Log::EVENT_REQUEST;
    row.method = Log::METHOD_POST;
    row.route = Log::ROUTE_FILE;
    row.ip = match address.ip() {
        std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        std::net::IpAddr::V6(ip) => ip.octets(),
    };
    let answered: Result<Response, (StatusCode, &'static str)> = async {
        let Path(id) = path.map_err(|rejection| {
            row.reason = Log::REASON_BAD_ADDRESS;
            (rejection.status(), "the address does not name a file")
        })?;
        let mut upload_table = state.uploads.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (StatusCode::INTERNAL_SERVER_ERROR, "the upload table is locked")
        })?;
        let position = upload_table
            .records()
            .map_err(|_| {
                row.reason = Log::REASON_UNREADABLE;
                (StatusCode::INTERNAL_SERVER_ERROR, "the uploads could not be read")
            })?
            .iter()
            .position(|upload| upload.writing == id)
            .ok_or_else(|| {
                row.reason = Log::REASON_NO_FILE;
                (StatusCode::NOT_FOUND, "there is no upload with that id")
            })?;
        let upload = upload_table.id_mut(position as u64 + 1).ok().flatten().ok_or_else(|| {
            row.reason = Log::REASON_NO_FILE;
            (StatusCode::NOT_FOUND, "there is no upload with that id")
        })?;
        let pieces = upload.size.div_ceil(PIECE_BYTES) as usize;
        if upload.have[..pieces].contains(&0) {
            row.reason = Log::REASON_NOT_WHOLE_ROWS;
            return Err((StatusCode::CONFLICT, "the file has not all arrived yet"));
        }
        let name = upload.name;
        let name = std::str::from_utf8(
            &name[..name.iter().position(|byte| *byte == 0).unwrap_or(name.len())],
        )
        .map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the file's name is not text",
            )
        })?;
        let mut file_path = [0u8; 384];
        let mut cursor = std::io::Cursor::new(&mut file_path[..]);
        std::io::Write::write_fmt(&mut cursor, format_args!("{}/{name}", state.files.display())).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the file's path is too long")
        })?;
        let end = cursor.position() as usize;
        let file_path = std::str::from_utf8(&file_path[..end]).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the file's path is not text")
        })?;
        let writing_table = state.writings.lock().map_err(|_| {
            row.reason = Log::REASON_TABLE_LOCKED;
            (StatusCode::INTERNAL_SERVER_ERROR, "the writing table is locked")
        })?;
        let writings = writing_table.records().map_err(|_| {
            row.reason = Log::REASON_UNREADABLE;
            (StatusCode::INTERNAL_SERVER_ERROR, "the writings could not be read")
        })?;
        let writing = writings.get((id as usize).wrapping_sub(1)).ok_or_else(|| {
            row.reason = Log::REASON_NO_WRITING;
            (StatusCode::NOT_FOUND, "there is no writing with that id")
        })?;
        row.writing = writing.id;
        let parts = &writing.part_slots[..writing.parts as usize];
        let mut content: Vec<(u32, String)> = Vec::new();
        // Lines in order, each line's timed words, then a line break at the line's last end. Words in no line follow.
        let mut placed = 0usize;
        for line in &writing.line_slots[..writing.lines as usize] {
            let first = usize::from(line.first_part).min(parts.len());
            let last = (first + usize::from(line.parts)).min(parts.len());
            let mut line_end = 0;
            for part in &parts[first..last] {
                if part.end_ms > part.start_ms {
                    let text = std::str::from_utf8(&part.text).unwrap_or("").trim_end_matches('\0');
                    content.push((part.start_ms, text.to_string()));
                    content.push((part.end_ms, String::new()));
                    line_end = line_end.max(part.end_ms);
                }
            }
            placed += last - first;
            if line_end > 0 {
                content.push((line_end, "\n".to_string()));
            }
        }
        for part in &parts[placed.min(parts.len())..] {
            if part.end_ms > part.start_ms {
                let text = std::str::from_utf8(&part.text).unwrap_or("").trim_end_matches('\0');
                content.push((part.start_ms, text.to_string()));
                content.push((part.end_ms, String::new()));
            }
        }
        if content.is_empty() {
            row.reason = Log::REASON_NO_TIMES;
            return Err((StatusCode::UNPROCESSABLE_ENTITY, "no word is timed yet"));
        }
        // At one time: a word first, its end mark next, a line break last.
        content.sort_by_key(|(at, text)| (*at, if text.is_empty() { 1 } else if text == "\n" { 2 } else { 0 }));
        let mut tag = match id3::Tag::read_from_path(file_path) {
            Ok(tag) => tag,
            Err(id3::Error { kind: id3::ErrorKind::NoTag, .. }) => id3::Tag::new(),
            Err(_) => {
                row.reason = Log::REASON_TAG_UNREADABLE;
                return Err((StatusCode::UNPROCESSABLE_ENTITY, "the sound has a tag this server cannot read"));
            }
        };
        use id3::TagLike;
        tag.remove("SYLT");
        tag.add_frame(id3::frame::SynchronisedLyrics {
            lang: "und".to_string(),
            timestamp_format: id3::frame::TimestampFormat::Ms,
            content_type: id3::frame::SynchronisedLyricsType::Lyrics,
            description: "edited".to_string(),
            content,
        });
        tag.write_to_path(file_path, id3::Version::Id3v24).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the sound could not be written")
        })?;
        let size = std::fs::metadata(file_path).map(|data| data.len()).map_err(|_| {
            row.reason = Log::REASON_OTHER;
            (StatusCode::INTERNAL_SERVER_ERROR, "the sound could not be measured")
        })?;
        upload.size = size;
        let pieces = (size.div_ceil(PIECE_BYTES) as usize).min(1024);
        for have in upload.have[..pieces].iter_mut() {
            *have = 1;
        }
        upload.changed = chrono::Utc::now().timestamp() as u64;
        upload.materialise();
        row.bytes = size;
        let body = Body::empty();
        let response = Response::new(body);
        Ok(response)
    }
    .await;
    row.status = answered.as_ref().map_or_else(
        |(status, _)| status.as_u16(),
        |response| response.status().as_u16(),
    );
    // A 4xx is a warning, a 5xx an error, else information.
    row.level = [Log::LEVEL_INFO, Log::LEVEL_WARN, Log::LEVEL_ERROR]
        [usize::from(row.status >= 400) + usize::from(row.status >= 500)];
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::error!("the lyrics log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(1);
            log.append(&mut row)
                .inspect_err(|error| tracing::error!(%error, "a lyrics request is not in the log"))
        });
    let response = answered?;
    Ok(response)
}
