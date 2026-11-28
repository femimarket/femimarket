use crate::core::table::{Stored, Table};
use crate::homecare_user::blob::log::Log;
use crate::homecare_user::blob::person::Person;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Query, Request};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Basic;
use axum_extra::typed_header::TypedHeaderRejection;
use std::sync::Mutex;
use zerocopy::{FromBytes, FromZeros, IntoBytes};

pub mod blob;

pub struct State {
    // The person table, in last-name order: rows move when new people are merged in, ids never do.
    pub people: Mutex<Table<Person>>,
    // People added since the server started; merged into the person table on the next start.
    pub new_people: Mutex<Table<Person>>,
    // Mutex: Only for writing request/event logs on completion
    pub log: Mutex<Table<Log>>,
}

// Every error a request can end in. into_response gives each its status and the text the page shows, a fixed string
// with no heap.
pub enum AppError {
    Unauthorized,
    NoLogins,
    PageUnreadable,
    PageUnparsed(&'static str),
    AnswerUnbuilt,
    UnusualCount,
    PeopleLocked,
    PeopleUnreadable,
    PersonWrongSize,
    NameMissing,
    NhsNumberInvalid,
    PostcodeMissing,
    NhsNumberTaken,
    AddLocked,
    AddUnreadable,
    AddUnwritten,
    LogWrongSize,
    LogKindUnknown,
    LogLocked,
    LogUnreadable,
    LogUnwritten,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            AppError::Unauthorized => {
                return (
                    StatusCode::UNAUTHORIZED,
                    [(header::WWW_AUTHENTICATE, "Basic realm=\"homecare user\"")],
                    "Log in to see the people you care for.",
                )
                    .into_response();
            }
            AppError::NoLogins => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "No one can log in yet. The server has no authbasic file. Add one to its config folder.",
            ),
            AppError::PageUnreadable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the page could not be read",
            ),
            AppError::PageUnparsed(text) => (StatusCode::INTERNAL_SERVER_ERROR, text),
            AppError::AnswerUnbuilt => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the answer could not be built",
            ),
            AppError::UnusualCount => (
                StatusCode::BAD_REQUEST,
                "People couldn't be loaded. The page asked for an unusual number of people. Reload the page.",
            ),
            AppError::PeopleLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "People couldn't be loaded. An earlier failure left the server's person list locked. Restart the server, then try again.",
            ),
            AppError::PeopleUnreadable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "People couldn't be loaded. The server couldn't read its person list. Try again in a moment.",
            ),
            AppError::PersonWrongSize => (
                StatusCode::BAD_REQUEST,
                "This person wasn't added. The form sent a record of the wrong size. Reload the page, then try again.",
            ),
            AppError::NameMissing => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "This person wasn't added. Their first or last name is empty. Type both names.",
            ),
            AppError::NhsNumberInvalid => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "This person wasn't added. The NHS number isn't a real one: it needs 10 digits and its last digit must match the check. Check the number on their NHS letter.",
            ),
            AppError::PostcodeMissing => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "This person wasn't added. Their postcode is empty. Type their postcode.",
            ),
            AppError::NhsNumberTaken => (
                StatusCode::CONFLICT,
                "This person wasn't added. Someone with this NHS number is already on the list. Search for the number to find them.",
            ),
            AppError::AddLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "This person wasn't added. An earlier failure left the server's person list locked. Restart the server, then add them again.",
            ),
            AppError::AddUnreadable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "This person wasn't added. The server couldn't read its person list to check the NHS number. Try again in a moment.",
            ),
            AppError::AddUnwritten => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "This person wasn't added. The server couldn't write them to its person list; it may be full. Try again in a moment.",
            ),
            AppError::LogWrongSize => (StatusCode::BAD_REQUEST, "a log is one 640-byte Log row"),
            AppError::LogKindUnknown => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "a page's log kind is one of the frontend KIND_ consts",
            ),
            AppError::LogLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the log table is poisoned",
            ),
            AppError::LogUnreadable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the log table could not be read",
            ),
            AppError::LogUnwritten => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the log row could not be written",
            ),
        };
        (status, text).into_response()
    }
}

static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

pub const PEOPLE_BYTES: u64 = 64 * 1024 * 1024; // 64 MB, sparse: 116,000 people
pub const NEW_PEOPLE_BYTES: u64 = 16 * 1024 * 1024; // 16 MB, sparse: 29,000 people added between two starts
pub const LOG_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GiB, sparse: 3.3 million log rows

// The initial fetch of the list, and every fetch after it and every search page.
pub const FIRST_FETCH: usize = 90;
pub const NEXT_FETCH: usize = 30;

// One day in ms.
const DAY: i64 = 24 * 60 * 60 * 1000;

// The page, read from disk on every request, so an edit shows on the next load without a rebuild.
const INDEX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/homecare_user/index.hcl");

// The homecare_user data folder, named after this module, inside the platform's data folder.
static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

impl State {
    // The Basic login a request sent, checked against the authbasic file, read on every request so a new line
    // works at once. Answers the login name, as a row's who.
    async fn authorize(
        &self,
        auth: &Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    ) -> Result<[u8; 32], AppError> {
        let TypedHeader(Authorization(basic)) =
            auth.as_ref().map_err(|_| AppError::Unauthorized)?;
        let logins = tokio::fs::read_to_string(&*crate::core::dirs::AUTHBASIC)
            .await
            .map_err(|_| AppError::NoLogins)?;
        if !logins
            .lines()
            .any(|line| line.split_once(' ') == Some((basic.username(), basic.password())))
        {
            return Err(AppError::Unauthorized);
        }
        let mut who = [0u8; 32];
        let length = basic.username().len().min(who.len());
        who[..length].copy_from_slice(&basic.username().as_bytes()[..length]);
        Ok(who)
    }

    // A caller's address as a Log row's ip: an IPv4 address in its IPv6 form.
    fn ip(address: std::net::SocketAddr) -> [u8; 16] {
        match address.ip() {
            std::net::IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
            std::net::IpAddr::V6(ip) => ip.octets(),
        }
    }
}

pub fn route() -> Router {
    let dirs = &*crate::core::dirs::DIRS;
    let name = module_path!()
        .rsplit("::")
        .next()
        .expect("the module path has a name");
    let dir = DIR.get_or_init(|| dirs.data_dir().join(name));
    std::fs::create_dir_all(dir).expect("could not make the homecare_user data folder");
    std::fs::create_dir_all(dirs.config_dir()).expect("could not make the config folder");
    let state: &'static State = STATE.get_or_init(|| {
        // The person table with every person from the new person table merged in, in last-name order, then the new
        // person table emptied. The merge is done in place, at start, before anything reads the table.
        let started = std::time::Instant::now();
        let mut people =
            Table::<Person>::open(dir, PEOPLE_BYTES, ()).expect("could not open the person table");
        let new_dir = dir.join("new");
        std::fs::create_dir_all(&new_dir).expect("could not make the new person folder");
        let new_people = Table::<Person>::open(&new_dir, NEW_PEOPLE_BYTES, ())
            .expect("could not open the new person table");
        let mut added: Vec<Person> = new_people
            .records()
            .expect("could not read the new person table")
            .iter()
            .map(|person| Person::read_from_bytes(person.as_bytes()).expect("a person row"))
            .collect();
        drop(new_people);
        if !added.is_empty() {
            for person in &mut added {
                people
                    .append(person)
                    .expect("could not add a new person to the person table");
            }
            let mut everyone: Vec<Person> = people
                .records()
                .expect("could not read the person table")
                .iter()
                .map(|person| Person::read_from_bytes(person.as_bytes()).expect("a person row"))
                .collect();
            everyone.sort_by_key(|person| {
                (
                    std::str::from_utf8(&person.last_name)
                        .unwrap_or("")
                        .trim_end_matches('\0')
                        .to_lowercase(),
                    std::str::from_utf8(&person.first_name)
                        .unwrap_or("")
                        .trim_end_matches('\0')
                        .to_lowercase(),
                )
            });
            for (at, person) in everyone.iter_mut().enumerate() {
                people
                    .set(at as u64 + 1, person)
                    .expect("could not write the person table in last-name order");
            }
            std::fs::remove_file(new_dir.join(Person::FILE))
                .expect("could not empty the new person table");
            tracing::info!(added = added.len(), people = everyone.len(), ms = %format!("{:.1}", started.elapsed().as_secs_f64() * 1000.0), "merged new people");
        }
        State {
            people: Mutex::new(people),
            new_people: Mutex::new(
                Table::open(&new_dir, NEW_PEOPLE_BYTES, ())
                    .expect("could not open the new person table"),
            ),
            log: Mutex::new(
                Table::open(dir, LOG_BYTES, ()).expect("could not open the log table"),
            ),
        }
    });

    Router::new()
        .route("/homecare_user/index.hcl", axum::routing::get(get_index))
        .route(
            "/api/homecare-user/people",
            axum::routing::get(get_people).post(post_person),
        )
        .route("/api/homecare-user/log", axum::routing::post(post_log))
        .route_layer(axum::middleware::from_fn_with_state(state, log_request))
        .with_state(state)
}

async fn get_index(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let source = tokio::fs::read_to_string(INDEX)
        .await
        .map_err(|_| AppError::PageUnreadable)?;
    let mut page = Vec::new();
    crate::core::hcl::command(&source, &mut page).map_err(AppError::PageUnparsed)?;
    let body = Body::from(page);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .map_err(|_| AppError::AnswerUnbuilt)?;
    Ok(response)
}

#[derive(serde::Deserialize)]
struct PeopleQuery {
    // Typed text matched against name, NHS number and postcode; empty matches everyone.
    #[serde(default)]
    q: String,
    // A Person STATUS_ const: In care is live, then Paused and Ended.
    status: u8,
    // How many matching people the page already has.
    #[serde(default)]
    skip: usize,
    // How many to answer: FIRST_FETCH for the initial fetch, NEXT_FETCH for every other.
    count: usize,
}

// One page of the people who match the status and the search, in last-name order, with how many match in all.
async fn get_people(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<PeopleQuery>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    if query.count != FIRST_FETCH && query.count != NEXT_FETCH {
        return Err(AppError::UnusualCount);
    }
    let name = query.q.trim().to_lowercase();
    // NHS numbers and postcodes are saved without spaces, so spaces typed in them are taken out.
    let code = query.q.replace(' ', "").to_uppercase();
    let people = state.people.lock().map_err(|_| AppError::PeopleLocked)?;
    // The person table is already in last-name order, so the matches come out in it.
    let matches = people
        .records()
        .map_err(|_| AppError::PeopleUnreadable)?
        .iter()
        .filter(|person| person.status == query.status)
        .filter(|person| {
            name.is_empty()
                || format!(
                    "{} {}",
                    std::str::from_utf8(&person.first_name)
                        .unwrap_or("")
                        .trim_end_matches('\0'),
                    std::str::from_utf8(&person.last_name)
                        .unwrap_or("")
                        .trim_end_matches('\0')
                )
                .to_lowercase()
                .contains(&name)
                || (person.nhs_number != 0 && format!("{:010}", person.nhs_number).contains(&code))
                || std::str::from_utf8(&person.postcode)
                    .unwrap_or("")
                    .contains(&code)
        });
    // The page's people, and how many match in all, for the search log.
    let mut page = Vec::new();
    let mut total = 0;
    for person in matches {
        if total >= query.skip && total < query.skip + query.count {
            page.extend_from_slice(person.as_bytes());
        }
        total += 1;
    }
    let mut builder = Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header("matches", total.to_string());
    if total > query.skip + query.count {
        builder = builder.header("more", "true");
    }
    let body = Body::from(page);
    let response = builder.body(body).map_err(|_| AppError::AnswerUnbuilt)?;
    Ok(response)
}

// Adds a person: their names, NHS number and postcode, one Person row. They go into the new person table, and the
// next start merges them into the person table in last-name order.
async fn post_person(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    body: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let mut row = Person::read_from_bytes(&body).map_err(|_| AppError::PersonWrongSize)?;
    if std::str::from_utf8(&row.first_name)
        .unwrap_or("")
        .trim_matches(|c: char| c == '\0' || c.is_whitespace())
        .is_empty()
        || std::str::from_utf8(&row.last_name)
            .unwrap_or("")
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .is_empty()
    {
        return Err(AppError::NameMissing);
    }
    // An NHS number is 10 digits and its last is the modulus 11 check digit of the first 9.
    let digits: Vec<u64> = format!("{:010}", row.nhs_number)
        .bytes()
        .map(|digit| (digit - b'0') as u64)
        .collect();
    if digits.len() != 10 || row.nhs_number == 0 {
        return Err(AppError::NhsNumberInvalid);
    }
    let sum: u64 = digits[..9]
        .iter()
        .zip((2..=10).rev())
        .map(|(digit, weight)| digit * weight)
        .sum();
    let check = (11 - sum % 11) % 11;
    if check == 10 || digits[9] != check {
        return Err(AppError::NhsNumberInvalid);
    }
    // Postcodes are saved without spaces, in capitals.
    let postcode = std::str::from_utf8(&row.postcode)
        .unwrap_or("")
        .replace(['\0', ' '], "")
        .to_uppercase();
    if postcode.is_empty() {
        return Err(AppError::PostcodeMissing);
    }
    row.postcode = [0; 8];
    let length = postcode.len().min(row.postcode.len());
    row.postcode[..length].copy_from_slice(&postcode.as_bytes()[..length]);
    let today = chrono::Utc::now().timestamp_millis().div_euclid(DAY) as i32;
    row.status = Person::STATUS_LIVE;
    row.ended = 0;
    if row.start == 0 {
        row.start = today;
    }
    if row.review_due == 0 {
        row.review_due = row.start + 365;
    }
    row.time = chrono::Utc::now().timestamp_millis();
    row.who = who;
    let id = {
        let people = state.people.lock().map_err(|_| AppError::AddLocked)?;
        let mut new_people = state.new_people.lock().map_err(|_| AppError::AddLocked)?;
        let mut highest = 0;
        for person in people
            .records()
            .map_err(|_| AppError::AddUnreadable)?
            .iter()
            .chain(new_people.records().map_err(|_| AppError::AddUnreadable)?)
        {
            if person.nhs_number == row.nhs_number {
                return Err(AppError::NhsNumberTaken);
            }
            highest = highest.max(person.id);
        }
        row.id = highest + 1;
        new_people
            .append(&mut row)
            .map_err(|_| AppError::AddUnwritten)?;
        row.id
    };
    let body = Body::from(id.to_string());
    Ok(Response::new(body))
}

async fn post_log(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    axum::extract::ConnectInfo(address): axum::extract::ConnectInfo<std::net::SocketAddr>,
    posted: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    // The page's Log row; the server writes over the fields it owns: id, time, who, ip and status.
    let mut row = Log::read_from_bytes(&posted).map_err(|_| AppError::LogWrongSize)?;
    if !(Log::KIND_OPENED..=Log::KIND_PRINTED).contains(&row.kind) {
        return Err(AppError::LogKindUnknown);
    }
    row.time = chrono::Utc::now().timestamp_millis();
    row.status = 200;
    row.who = who;
    row.ip = State::ip(address);
    let mut log = state.log.lock().map_err(|_| AppError::LogLocked)?;
    row.id = log.records().map_err(|_| AppError::LogUnreadable)?.len() as u64 + 1;
    log.append(&mut row).map_err(|_| AppError::LogUnwritten)?;
    Ok(Response::new(Body::empty()))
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
    // What the request is: an event the page posted, or the page and its data.
    row.kind = match path.split('/').nth(3) {
        Some("log") => Log::KIND_EVENT,
        _ => Log::KIND_PAGE,
    };
    let query = request
        .uri()
        .path_and_query()
        .map(|whole| whole.as_str())
        .unwrap_or(path)
        .as_bytes();
    let length = query.len().min(row.query.len());
    row.query[..length].copy_from_slice(&query[..length]);
    row.ip = State::ip(address);
    let response = next.run(request).await;
    row.status = response.status().as_u16();
    row.ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
    let _logged = state
        .log
        .lock()
        .inspect_err(|_| tracing::warn!("the homecare_user log table is poisoned"))
        .map(|mut log| {
            row.id = log.records().map(|rows| rows.len() as u64 + 1).unwrap_or(0);
            log.append(&mut row).inspect_err(
                |error| tracing::warn!(%error, "a homecare_user request is not in the log"),
            )
        });
    response
}
