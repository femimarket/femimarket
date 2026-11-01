use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use base64::Engine;
use rust::core::table::Table;
use rust::music_songs::blob::like::Like;
use rust::music_songs::blob::log::Log;
use rust::music_songs::blob::search::Search;
use rust::music_songs::blob::song::Song;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tower::ServiceExt;
use zerocopy::{FromBytes, FromZeros};

/// The test login, written into each test home's config folder as the router reads it: the text, then zeros to 32 bytes.
const USERNAME: &str = "songs";
const PASSWORD: &str = "test password";

/// One folder per data set: the 38 hand-made songs of `HAND_MADE`, then 1,000 songs of 300-word lyrics; with
/// `MUSIC_SONGS_COUNT` set, that many songs of 300-word lyrics (10 has no hand-made songs). The router keeps one set
/// of tables per process, so another data set runs in a child process.
static ROUTER: OnceLock<(axum::Router, std::path::PathBuf, Duration)> = OnceLock::new();

fn router() -> &'static (axum::Router, std::path::PathBuf, Duration) {
    ROUTER.get_or_init(|| {
        let count: usize = std::env::var("MUSIC_SONGS_COUNT")
            .ok()
            .and_then(|count| count.parse().ok())
            .unwrap_or(1000);
        let ten = count == 10;
        // One fixed home per data set: the next run empties it, so runs never pile up on disk.
        let home = std::env::temp_dir().join(format!("music-songs-{count}"));
        let _ = std::fs::remove_dir_all(&home);
        // The router finds its folder with the directories crate, which reads HOME: this data set's home holds it.
        // SAFETY: set once, inside the router's one-time setup, before the router reads it.
        unsafe { std::env::set_var("HOME", &home) };
        let dirs = directories::ProjectDirs::from("market", "femi", "thebestapps")
            .expect("the test home has no data folder");
        let dir = dirs.data_dir().join("music_songs");
        std::fs::create_dir_all(dirs.config_dir())
            .expect("the test config folder could not be made");
        let mut username = [0u8; 32];
        username[..USERNAME.len()].copy_from_slice(USERNAME.as_bytes());
        std::fs::write(dirs.config_dir().join("username"), username)
            .expect("the test username could not be written");
        // The test login, as authorize reads it: one `name password` line.
        std::fs::write(
            dirs.config_dir().join("authbasic"),
            format!("{USERNAME} {PASSWORD}\nlistener other password\n"),
        )
        .expect("the test authbasic file could not be written");
        std::fs::create_dir_all(dir.join("files")).expect("the test folder could not be made");
        let mut songs = Table::<Song>::open(&dir, rust::music_songs::SONG_BYTES, ())
            .expect("the song table could not be opened");
        let mut add = |name: &str, project: &str, genre: &str, lyrics: &str| {
            let mut song = Song::new_zeroed();
            song.name[..name.len()].copy_from_slice(name.as_bytes());
            song.project[..project.len()].copy_from_slice(project.as_bytes());
            song.genre[..genre.len()].copy_from_slice(genre.as_bytes());
            song.lyrics[..lyrics.len()].copy_from_slice(lyrics.as_bytes());
            let image = format!(
                "{}.jpg",
                songs
                    .records()
                    .expect("the song table could not be read")
                    .len()
                    + 1
            );
            song.image[..image.len()].copy_from_slice(image.as_bytes());
            songs
                .append(&mut song)
                .expect("a song could not be written");
        };
        if !ten {
            add("love story", "first", "pop", "walking home alone"); // 1
            add(
                "summer days",
                "second",
                "pop",
                "i love you\nmore than words",
            ); // 2
            add("lovely", "third", "jazz", "a quiet evening"); // 3
            add("rain", "fourth", "folk", "nothing here"); // 4
            add("dry", "rain", "folk", "nothing there"); // 5
            add("dust", "fifth", "rain", "nothing anywhere"); // 6
            add("shout", "sixth", "folk", "LOVE in capitals"); // 7
            add("long", "seventh", "folk", &["abcdefghij"; 7].join(" ")); // 8
            for index in 0..30 {
                add(&format!("filler {index}"), "eighth", "folk", "filler words"); // 9 to 38
            }
        }
        // Generated words have no `v` and no `r`, so they never match the hand-made songs' searches.
        let mut seed: u64 = 7;
        let mut next = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            seed >> 33
        };
        let letters = b"abcdefghijklmnopqstuwxyz";
        let words: Vec<String> = (0..5000)
            .map(|_| {
                (0..3 + next() % 6)
                    .map(|_| letters[next() as usize % letters.len()] as char)
                    .collect()
            })
            .collect();
        for index in 0..count {
            let lyrics: String = (0..300)
                .map(|word| {
                    format!(
                        "{}{}",
                        words[next() as usize % words.len()],
                        if word % 8 == 7 { '\n' } else { ' ' }
                    )
                })
                .collect();
            add(
                &format!("song {index}"),
                "project",
                "genre",
                lyrics.trim_end(),
            );
        }
        drop(songs);
        let started = Instant::now();
        // The tests call the router with no network connection, so the caller's address is given here.
        let router =
            rust::music_songs::route().layer(axum::extract::connect_info::MockConnectInfo(
                std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
            ));
        (router, dir, started.elapsed())
    })
}

fn authorization() -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{USERNAME}:{PASSWORD}"))
    )
}

async fn send(
    method: &str,
    uri: &str,
    auth: Option<&str>,
    body: impl AsRef<[u8]>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(auth) = auth {
        request = request.header(header::AUTHORIZATION, auth);
    }
    let response = router()
        .0
        .clone()
        .oneshot(
            request
                .body(Body::from(body.as_ref().to_vec()))
                .expect("the request could not be built"),
        )
        .await
        .expect("the router failed");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body could not be read");
    (status, headers, bytes.to_vec())
}

/// A Log row as the screen posts it: its kind, song and text, every other field zero.
fn log_row(kind: u8, song: u64, text: &str) -> Vec<u8> {
    let mut row = Log::new_zeroed();
    row.kind = kind;
    row.song = song;
    row.query[..text.len()].copy_from_slice(text.as_bytes());
    zerocopy::IntoBytes::as_bytes(&row).to_vec()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(
        &bytes[..bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len())],
    )
    .into_owned()
}

/// The search's rows: song id, field and line.
async fn search(query: &str) -> (StatusCode, axum::http::HeaderMap, Vec<(u64, u8, String)>) {
    let (status, headers, body) = send(
        "GET",
        &format!("/api/music-songs/search?{query}"),
        Some(&authorization()),
        "",
    )
    .await;
    let rows = body
        .chunks_exact(size_of::<Search>())
        .map(|bytes| {
            let row = Search::read_from_bytes(bytes).expect("a search row is 256 bytes");
            (row.song, row.field, text(&row.line))
        })
        .collect();
    (status, headers, rows)
}

/// The listed songs' names.
async fn songs(skip: usize) -> (StatusCode, axum::http::HeaderMap, Vec<String>) {
    let (status, headers, body) = send(
        "GET",
        &format!("/api/music-songs/list?skip={skip}"),
        Some(&authorization()),
        "",
    )
    .await;
    let names = body
        .chunks_exact(size_of::<Song>())
        .map(|bytes| {
            text(
                &Song::read_from_bytes(bytes)
                    .expect("a song row is its size")
                    .name,
            )
        })
        .collect();
    (status, headers, names)
}

fn ids(rows: &[(u64, u8, String)]) -> Vec<u64> {
    rows.iter().map(|row| row.0).collect()
}

fn log_rows(kind: u8, query: &str) -> usize {
    let log = Table::<Log>::open(&router().1, rust::music_songs::LOG_BYTES, ())
        .expect("the log table could not be opened");
    log.records()
        .expect("the log table could not be read")
        .iter()
        .filter(|row| row.kind == kind && row.query.starts_with(query.as_bytes()))
        .count()
}

/// A file link as the screen builds it: the username as its key.
fn file(name: &str) -> String {
    format!(
        "/api/music-songs/file/{name}?key={}",
        url::form_urlencoded::byte_serialize(USERNAME.as_bytes()).collect::<String>()
    )
}

async fn median_love() -> Duration {
    search("q=love&skip=0").await;
    let mut took = Vec::new();
    for _ in 0..51 {
        let started = Instant::now();
        search("q=love&skip=0").await;
        took.push(started.elapsed());
    }
    took.sort();
    took[25]
}

#[tokio::test]
async fn authenticated_get_serves_index_hcl() {
    let (status, _, body) = send("GET", "/api/music-songs", Some(&authorization()), "").await;
    assert_eq!(status, StatusCode::OK);
    let mut page = Vec::new();
    rust::core::hcl::command(include_str!("../../src/music_songs/index.hcl"), &mut page)
        .expect("the page parses");
    assert_eq!(body, page, "the page is answered parsed");
}

#[tokio::test]
async fn get_of_the_player_serves_player_hcl() {
    let (status, _, body) =
        send("GET", "/api/music-songs/player", Some(&authorization()), "").await;
    assert_eq!(status, StatusCode::OK);
    let mut page = Vec::new();
    rust::core::hcl::command(include_str!("../../src/music_songs/player.hcl"), &mut page)
        .expect("the page parses");
    assert_eq!(body, page, "the page is answered parsed");
}

#[tokio::test]
async fn opening_the_player_writes_one_opened_player_event_row() {
    let before = log_rows(Log::KIND_OPENED_PLAYER, "");
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/log",
        Some(&authorization()),
        log_row(Log::KIND_OPENED_PLAYER, 1, ""),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(log_rows(Log::KIND_OPENED_PLAYER, ""), before + 1);
}

#[test]
fn the_player_writes_its_opened_event_as_the_log_kind_const() {
    let screen = include_str!("../../src/music_songs/player.hcl");
    let write = format!(
        ", {}, 1, {})",
        std::mem::offset_of!(Log, kind),
        Log::KIND_OPENED_PLAYER
    );
    assert!(
        screen.contains(&write),
        "player.hcl does not write `{write}`"
    );
}

#[tokio::test]
async fn search_matches_lyrics_name_project_and_genre() {
    let (_, _, results) = search("q=love&skip=0").await;
    assert_eq!(results[0].1, Search::FIELD_LYRICS);
    let (_, _, results) = search("q=rain&skip=0").await;
    let fields: Vec<u8> = results.iter().map(|row| row.1).collect();
    assert_eq!(
        fields,
        [
            Search::FIELD_NAME,
            Search::FIELD_PROJECT,
            Search::FIELD_GENRE
        ]
    );
}

#[tokio::test]
async fn love_in_one_songs_lyrics_and_another_songs_name_lists_the_lyrics_song_first() {
    let (_, _, results) = search("q=love&skip=0").await;
    assert_eq!(ids(&results)[0], 2);
    assert!(ids(&results)[1..].contains(&1), "{results:?}");
}

#[tokio::test]
async fn in_search_results_a_song_matched_by_name_ranks_above_project_and_project_above_genre() {
    let (_, _, results) = search("q=rain&skip=0").await;
    assert_eq!(ids(&results), [4, 5, 6]);
}

#[tokio::test]
async fn a_search_matches_word_starts_lov_and_love_find_love_and_lovely_and_lovely_finds_lovely() {
    for typed in ["lov", "love"] {
        let (_, _, results) = search(&format!("q={typed}&skip=0")).await;
        let found = ids(&results);
        assert!(
            [1, 2, 3].iter().all(|id| found.contains(id)),
            "{typed}: {found:?}"
        );
    }
    let (_, _, results) = search("q=lovely&skip=0").await;
    assert_eq!(ids(&results), [3]);
}

#[tokio::test]
async fn searching_love_in_capitals_does_not_find_songs_with_love() {
    let (_, _, results) = search("q=LOVE&skip=0").await;
    assert_eq!(ids(&results), [7]);
}

#[tokio::test]
async fn searching_love_shows_lines_starting_with_love() {
    let (_, _, results) = search("q=love&skip=0").await;
    assert!(
        !results.is_empty() && results.iter().all(|row| row.2.starts_with("love")),
        "{results:?}"
    );
}

#[tokio::test]
async fn typed_text_over_55_bytes_is_cut_to_55() {
    let typed = ["abcdefghij"; 9].join("+");
    assert!(typed.len() > 55);
    let (_, _, results) = search(&format!("q={typed}&skip=0")).await;
    assert_eq!(ids(&results), [8]);
}

#[tokio::test]
async fn an_empty_search_is_a_bad_request() {
    let (status, _, _) = search("q=&skip=0").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn on_empty_search_the_client_lists_the_first_20_songs() {
    let (status, _, names) = songs(0).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names.len(), 20);
    assert_eq!(names[0], "love story");
}

#[tokio::test]
async fn on_an_empty_search_box_show_more_adds_the_next_20_songs() {
    let (_, _, names) = songs(20).await;
    assert_eq!(names.len(), 20);
    assert_eq!(names[0], "filler 12");
}

#[tokio::test]
async fn show_more_is_hidden_when_no_more_results_are_left() {
    let (_, headers, results) = search("q=rain&skip=0").await;
    assert!(
        results.len() < 20,
        "a page that is not full has no more after it"
    );
    assert!(
        headers.get("more").is_none(),
        "the last page has no more header"
    );
    let (_, headers, _) = search("q=filler&skip=0").await;
    assert_eq!(headers["more"], "true", "30 songs match, so 10 are left");
    let (_, headers, _) = songs(20).await;
    assert_eq!(headers["more"], "true", "the list holds over 40 songs");
    let (_, headers, names) = songs(1030).await;
    assert!(
        names.len() < 20 && headers.get("more").is_none(),
        "the list's last page has no more header"
    );
}

#[tokio::test]
async fn setting_a_songs_like_rating_keeps_it() {
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/rate/3/200",
        Some(&authorization()),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) =
        send("GET", "/api/music-songs/like/3", Some(&authorization()), "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, [200], "the answer is the rating, one byte");
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/rate/99999/1",
        Some(&authorization()),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_search_writes_one_backend_log_row() {
    let before = log_rows(Log::KIND_SEARCH, "q=backendmarker&skip=0");
    search("q=backendmarker&skip=0").await;
    assert_eq!(
        log_rows(Log::KIND_SEARCH, "q=backendmarker&skip=0"),
        before + 1
    );
}

#[tokio::test]
async fn a_search_writes_one_frontend_event_row() {
    let before = log_rows(Log::KIND_SEARCHED, "frontendmarker");
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/log",
        Some(&authorization()),
        log_row(Log::KIND_SEARCHED, 0, "frontendmarker"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(log_rows(Log::KIND_SEARCHED, "frontendmarker"), before + 1);
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/log",
        Some(&authorization()),
        log_row(Log::KIND_SEARCH, 0, "frontendmarker"),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a backend kind is not a frontend event"
    );
}

#[tokio::test]
async fn malicious_user_test_a_file_link_without_the_key_is_refused() {
    let (status, _, body) = send("GET", "/api/music-songs/file/1.mp3?key=wrong", None, "").await;
    assert_eq!(
        (status, text(&body).as_str()),
        (
            StatusCode::FORBIDDEN,
            "This song can't be played. Its link has the wrong key. Log in again to get a new link."
        )
    );
    let (status, _, _) = send("GET", "/api/music-songs/file/1.jpg", None, "").await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "a link without a key needs the login"
    );
    let (status, _, _) = send(
        "GET",
        "/api/music-songs/file/1.jpg",
        Some(&authorization()),
        "",
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "with the login, a link without a key reaches the file"
    );
    let (status, _, _) = send("GET", &file("1.mp3"), None, "").await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "the right key gets past the check to a missing file"
    );
}

#[tokio::test]
async fn a_song_link_keyed_with_any_login_name_plays_though_the_username_file_differs() {
    // The username file holds `songs`; `listener` is the second login in authbasic, as a page logged in as it sends.
    std::fs::write(router().1.join("files").join("6.mp3"), b"ID3 other bytes")
        .expect("the audio file could not be written");
    let (status, _, body) = send("GET", "/api/music-songs/file/6.mp3?key=listener", None, "").await;
    assert_eq!(
        (status, body.as_slice()),
        (StatusCode::OK, &b"ID3 other bytes"[..])
    );
}

#[tokio::test]
async fn an_image_is_served_by_its_file_name() {
    std::fs::write(router().1.join("files").join("9.jpg"), b"JPG cover bytes")
        .expect("the image file could not be written");
    let (status, _, body) = send("GET", &file("9.jpg"), None, "").await;
    assert_eq!(
        (status, body.as_slice()),
        (StatusCode::OK, &b"JPG cover bytes"[..])
    );
}

#[tokio::test]
async fn fuzz_test_random_search_text_never_crashes_the_server() {
    let mut seed: u64 = 11;
    for _ in 0..2000 {
        let mut query = String::from("skip=0&q=");
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        for _ in 0..(seed >> 58) * 4 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            query.push_str(&format!("%{:02X}", (seed >> 56) as u8));
        }
        let (status, _, _) = search(&query).await;
        assert_ne!(status, StatusCode::INTERNAL_SERVER_ERROR, "{query}");
    }
    let (status, _, rows) = search("q=l&skip=18446744073709551615").await;
    assert_eq!(
        (status, rows.len()),
        (StatusCode::OK, 0),
        "a skip past the end is an empty page"
    );
    let (status, _, names) = songs(usize::MAX).await;
    assert_eq!(
        (status, names.len()),
        (StatusCode::OK, 0),
        "a skip past the end is an empty page"
    );
    for query in [
        "q=a&skip=x",
        "q=a&skip=-1",
        "q=%25&skip=0",
        "q=%G&skip=0",
        "q=%4&skip=0",
        "skip=0",
        "q=a",
    ] {
        let (status, _, _) = search(query).await;
        assert_ne!(status, StatusCode::INTERNAL_SERVER_ERROR, "{query}");
    }
}

#[tokio::test]
async fn stress_test_server_start_finishes_within_30_s_at_1000_songs_of_300_word_lyrics() {
    assert!(
        router().2 < Duration::from_secs(30),
        "start took {:?}",
        router().2
    );
}

#[tokio::test]
async fn stress_test_search_filler_answers_within_16_ms_at_1000_songs_of_300_word_lyrics() {
    search("q=filler&skip=0").await;
    let started = Instant::now();
    let (status, _, results) = search("q=filler&skip=0").await;
    let took = started.elapsed();
    assert_eq!((status, results.len()), (StatusCode::OK, 20));
    assert!(took < Duration::from_millis(16), "took {took:?}");
}

#[tokio::test]
async fn stress_test_search_love_answers_within_16_ms_at_1000_songs_of_300_word_lyrics() {
    search("q=love&skip=0").await;
    let started = Instant::now();
    let (status, _, results) = search("q=love&skip=0").await;
    let took = started.elapsed();
    assert_eq!(status, StatusCode::OK);
    assert!(!results.is_empty());
    assert!(took < Duration::from_millis(16), "took {took:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn stress_test_100_searches_at_once_all_answer_at_1000_songs_of_300_word_lyrics() {
    router();
    let searches: Vec<_> = (0..100)
        .map(|index| {
            tokio::spawn(search(if index % 2 == 0 {
                "q=filler&skip=0"
            } else {
                "q=love&skip=0"
            }))
        })
        .collect();
    for running in searches {
        let (status, _, results) = running.await.expect("a search task failed");
        assert_eq!(status, StatusCode::OK);
        assert!(!results.is_empty());
    }
}

/// Run alone in a child process with `MUSIC_SONGS_COUNT` set: prints the median "love" search at that many songs.
#[tokio::test]
async fn median_at_count_songs() {
    if std::env::var_os("MUSIC_SONGS_COUNT").is_some() {
        println!("median_ns={}", median_love().await.as_nanos());
    }
}

/// The median "love" search of a child process run on `count` songs.
fn median_in_child(count: usize) -> Duration {
    let child =
        std::process::Command::new(std::env::current_exe().expect("the test binary has no path"))
            .args([
                "music_songs::median_at_count_songs",
                "--exact",
                "--nocapture",
            ])
            .env("MUSIC_SONGS_COUNT", count.to_string())
            .output()
            .expect("the child run could not start");
    let output = String::from_utf8_lossy(&child.stdout);
    let nanos: u64 = output
        .lines()
        .find_map(|line| line.strip_prefix("median_ns="))
        .and_then(|nanos| nanos.parse().ok())
        .unwrap_or_else(|| panic!("the {count}-song run printed no median: {output}"));
    Duration::from_nanos(nanos)
}

/// REQUIREMENTS' 100x: about 33 GB of search rows on disk, so it runs only when asked: `--ignored`.
#[tokio::test]
#[ignore = "100x data, about 33 GB on disk: run with --ignored"]
async fn stress_test_search_love_answers_as_fast_at_100000_songs_as_at_1000_songs_of_300_word_lyrics()
 {
    let large = median_in_child(100_000);
    let small = median_love().await;
    assert!(
        large <= small * 2 + Duration::from_millis(1),
        "1,000 songs {small:?}, 100,000 songs {large:?}"
    );
}

#[tokio::test]
async fn stress_test_search_love_answers_as_fast_at_10000_songs_as_at_1000_songs_of_300_word_lyrics()
 {
    let large = median_in_child(10_000);
    let small = median_love().await;
    assert!(
        large <= small * 2 + Duration::from_millis(1),
        "1,000 songs {small:?}, 10,000 songs {large:?}"
    );
}

#[tokio::test]
async fn stress_test_search_love_answers_as_fast_at_1000_songs_as_at_10_songs_of_300_word_lyrics() {
    let small = median_in_child(10);
    let large = median_love().await;
    assert!(
        large <= small * 2 + Duration::from_millis(1),
        "10 songs {small:?}, 1,000 songs {large:?}"
    );
}

#[tokio::test]
async fn the_screens_parse_as_the_app_reads_them() {
    for (name, source) in [
        ("index.hcl", include_str!("../../src/music_songs/index.hcl")),
        (
            "player.hcl",
            include_str!("../../src/music_songs/player.hcl"),
        ),
    ] {
        rust::core::hcl::command(source, &mut std::io::sink())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

#[tokio::test]
async fn a_song_is_read_by_its_id() {
    let (status, _, body) =
        send("GET", "/api/music-songs/song/2", Some(&authorization()), "").await;
    assert_eq!(status, StatusCode::OK);
    let song = Song::read_from_bytes(&body).expect("a song row is its size");
    assert_eq!(
        (text(&song.name), text(&song.project), text(&song.genre)),
        (
            "summer days".to_string(),
            "second".to_string(),
            "pop".to_string()
        )
    );
    let (status, _, _) = send("GET", "/api/music-songs/song/0", Some(&authorization()), "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(
        "GET",
        "/api/music-songs/song/999999",
        Some(&authorization()),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn malicious_user_test_oversized_or_unknown_requests_are_refused() {
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/log",
        Some(&authorization()),
        "x".repeat(641),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "a log is one 640-byte Log row"
    );
    let (status, _, _) = send("GET", &file("..%2Flog"), None, "").await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "a file name cannot leave files/"
    );
    let (status, _, _) = send(
        "POST",
        "/api/music-songs/rate/1/256",
        Some(&authorization()),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a rating is 0 to 255");
}

#[tokio::test]
async fn a_songs_audio_is_served_through_its_key_link_and_scrubs_by_byte_range() {
    std::fs::write(router().1.join("files").join("5.mp3"), b"ID3 song bytes")
        .expect("the audio file could not be written");
    let url = file("5.mp3");
    let (status, _, body) = send("GET", &url, None, "").await;
    assert_eq!(
        (status, body.as_slice()),
        (StatusCode::OK, &b"ID3 song bytes"[..])
    );
    let response = router()
        .0
        .clone()
        .oneshot(
            Request::builder()
                .uri(&url)
                .header(header::RANGE, "bytes=4-7")
                .body(Body::empty())
                .expect("the request could not be built"),
        )
        .await
        .expect("the router failed");
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body could not be read");
    assert_eq!(&bytes[..], b"song");
}

#[tokio::test]
async fn search_paginates_20_results_at_a_time() {
    let (status, _, first) = search("q=filler&skip=0").await;
    assert_eq!((status, first.len()), (StatusCode::OK, 20));
    let (_, _, second) = search("q=filler&skip=20").await;
    assert!(
        !second.is_empty() && second.len() < 20,
        "30 songs match: {} on the second page",
        second.len()
    );
    assert!(
        ids(&first).iter().all(|id| !ids(&second).contains(id)),
        "the second page holds other songs"
    );
    let (_, _, third) = search(&format!("q=filler&skip={}", 20 + second.len())).await;
    assert_eq!(third.len(), 0);
}

#[tokio::test]
async fn a_backend_log_row_records_who_asked_and_the_answer() {
    search("q=whomarker&skip=0").await;
    let log = Table::<Log>::open(&router().1, rust::music_songs::LOG_BYTES, ())
        .expect("the log table could not be opened");
    let rows = log.records().expect("the log table could not be read");
    let known = rows
        .iter()
        .find(|row| row.query.starts_with(b"q=whomarker&"))
        .expect("the search is logged");
    assert_eq!(
        (text(&known.who), known.status),
        (USERNAME.to_string(), 200)
    );
}

#[tokio::test]
async fn a_backend_log_row_records_how_many_songs_were_answered() {
    let (_, _, results) = search("q=rain&skip=0").await;
    let (_, _, names) = songs(0).await;
    let log = Table::<Log>::open(&router().1, rust::music_songs::LOG_BYTES, ())
        .expect("the log table could not be opened");
    let rows = log.records().expect("the log table could not be read");
    let searched = rows
        .iter()
        .find(|row| row.status == 200 && row.query.starts_with(b"q=rain&skip=0\0"))
        .expect("the search is logged");
    assert_eq!(searched.results as usize, results.len());
    let listed = rows
        .iter()
        .find(|row| {
            row.status == 200 && row.kind == Log::KIND_SEARCH && row.query.starts_with(b"skip=0\0")
        })
        .expect("the list is logged");
    assert_eq!(listed.results as usize, names.len());
}

#[tokio::test]
async fn a_backend_log_row_records_the_song_a_request_names() {
    send(
        "GET",
        "/api/music-songs/like/977",
        Some(&authorization()),
        "",
    )
    .await;
    send("GET", &file("978.mp3"), None, "").await;
    let log = Table::<Log>::open(&router().1, rust::music_songs::LOG_BYTES, ())
        .expect("the log table could not be opened");
    let rows = log.records().expect("the log table could not be read");
    assert!(
        rows.iter()
            .any(|row| row.song == 977 && row.status == 200 && row.kind == Log::KIND_LIKE),
        "the like read names song 977 and is logged as a like read"
    );
    let row = rows
        .iter()
        .find(|row| row.song == 978 && row.kind == Log::KIND_AUDIO)
        .expect("the file request names song 978");
    assert!(
        row.query.iter().all(|byte| *byte == 0),
        "the log never holds the key"
    );
}

#[test]
fn the_song_and_like_tables_hold_100_times_the_1000_tested_songs() {
    assert!(rust::music_songs::SONG_BYTES as usize / size_of::<Song>() >= 100_000);
    assert!(rust::music_songs::LIKE_BYTES as usize / size_of::<Like>() >= 100_000);
}

#[test]
fn the_log_table_holds_3_million_requests_and_events() {
    assert!(rust::music_songs::LOG_BYTES as usize / size_of::<Log>() >= 3_000_000);
}

#[test]
fn every_route_the_screens_call_is_a_route_mod_rs_serves() {
    let routes = include_str!("../../src/music_songs/mod.rs");
    for screen in [
        include_str!("../../src/music_songs/index.hcl"),
        include_str!("../../src/music_songs/player.hcl"),
    ] {
        for call in screen.split("/api/music-songs/").skip(1) {
            let route = call.split(['/', '?', '"']).next().unwrap_or("");
            assert!(
                routes.contains(&format!("\"/api/music-songs/{route}")),
                "a screen calls /api/music-songs/{route}, which mod.rs does not serve"
            );
        }
    }
}

/// index.hcl's `record` blocks as the reader takes them: each record's size and each field's kind, place and length.
fn records()
-> std::collections::HashMap<String, (u64, std::collections::HashMap<String, (String, u64, u64)>)> {
    let mut json = Vec::new();
    rust::core::hcl::command(include_str!("../../src/music_songs/index.hcl"), &mut json)
        .expect("index.hcl does not parse");
    let tree: serde_json::Value = serde_json::from_slice(&json).expect("the tree is not json");
    let number = |expr: &serde_json::Value| {
        expr["num"].as_f64().expect("a record holds plain numbers") as u64
    };
    let mut records = std::collections::HashMap::new();
    for item in tree[0]["block"]["body"]
        .as_array()
        .expect("the screen has a body")
    {
        let block = &item["block"];
        if block["kind"] != "record" {
            continue;
        }
        let mut size = 0;
        let mut fields = std::collections::HashMap::new();
        for line in block["body"].as_array().expect("a record has a body") {
            let attr = &line["attr"];
            let name = attr["name"]
                .as_str()
                .expect("an attribute has a name")
                .to_string();
            if name == "size" {
                size = number(&attr["expr"]);
            } else {
                let call = &attr["expr"]["call"];
                let args = call["args"]
                    .as_array()
                    .expect("a field is text(at, size) or number(at, size)");
                fields.insert(
                    name,
                    (
                        call["name"]
                            .as_str()
                            .expect("a field names its kind")
                            .to_string(),
                        number(&args[0]),
                        number(&args[1]),
                    ),
                );
            }
        }
        records.insert(
            block["labels"][0]
                .as_str()
                .expect("a record is named")
                .to_string(),
            (size, fields),
        );
    }
    records
}

#[test]
fn every_offset_the_screen_reads_matches_the_rows() {
    let records = records();
    let field = |record: &str, name: &str| records[record].1[name].clone();
    let at = |kind: &str, at: usize, size: usize| (kind.to_string(), at as u64, size as u64);
    let song = Song::new_zeroed();
    assert_eq!(records["song"].0, size_of::<Song>() as u64);
    assert_eq!(
        field("song", "name"),
        at("text", std::mem::offset_of!(Song, name), song.name.len())
    );
    assert_eq!(
        field("song", "project"),
        at(
            "text",
            std::mem::offset_of!(Song, project),
            song.project.len()
        )
    );
    assert_eq!(
        field("song", "genre"),
        at("text", std::mem::offset_of!(Song, genre), song.genre.len())
    );
    assert_eq!(
        field("song", "lyrics"),
        at(
            "text",
            std::mem::offset_of!(Song, lyrics),
            song.lyrics.len()
        )
    );
    assert_eq!(
        field("song", "image"),
        at("text", std::mem::offset_of!(Song, image), song.image.len())
    );
    let search = Search::new_zeroed();
    assert_eq!(records["search_hit"].0, size_of::<Search>() as u64);
    assert_eq!(
        field("search_hit", "id"),
        at(
            "number",
            std::mem::offset_of!(Search, song),
            size_of_val(&search.song)
        )
    );
    assert_eq!(
        field("search_hit", "field"),
        at(
            "number",
            std::mem::offset_of!(Search, field),
            size_of_val(&search.field)
        )
    );
    assert_eq!(
        field("search_hit", "snippet"),
        at(
            "text",
            std::mem::offset_of!(Search, line),
            search.line.len()
        )
    );
    // A like answer is the rating's one byte.
    assert_eq!(records["like"].0, 1);
    assert_eq!(field("like", "rating"), at("number", 0, 1));
    let log = Log::new_zeroed();
    assert_eq!(records["log"].0, size_of::<Log>() as u64);
    assert_eq!(
        field("log", "song"),
        at(
            "number",
            std::mem::offset_of!(Log, song),
            size_of_val(&log.song)
        )
    );
    assert_eq!(
        field("log", "kind"),
        at(
            "number",
            std::mem::offset_of!(Log, kind),
            size_of_val(&log.kind)
        )
    );
    assert_eq!(
        field("log", "query"),
        at("text", std::mem::offset_of!(Log, query), log.query.len())
    );
}

#[test]
fn every_event_kind_the_screen_writes_is_its_log_kind_const() {
    let screen = include_str!("../../src/music_songs/index.hcl");
    for kind in Log::KIND_OPENED..=Log::KIND_RATED {
        let write = format!("record(\"log\", {{ song = ");
        let kind_write = format!("kind = {kind}, query = ");
        assert!(
            screen.split(&write).skip(1).any(|body| body
                .split('}')
                .next()
                .unwrap_or("")
                .contains(&kind_write)),
            "index.hcl does not write a log row of kind {kind}"
        );
    }
}

#[test]
fn the_screens_matched_by_names_sit_at_their_search_field_consts() {
    let screen = include_str!("../../src/music_songs/index.hcl");
    let mut names = [""; 5];
    names[usize::from(Search::FIELD_LYRICS)] = "lyrics";
    names[usize::from(Search::FIELD_NAME)] = "name";
    names[usize::from(Search::FIELD_PROJECT)] = "project";
    names[usize::from(Search::FIELD_GENRE)] = "genre";
    let matched = format!("value = {names:?}");
    assert!(
        screen.contains(&matched),
        "index.hcl does not hold `{matched}`"
    );
}

#[tokio::test]
async fn malicious_user_test_a_request_without_the_right_login_gets_401_asking_for_basic() {
    let wrong = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{USERNAME}:wrong"))
    );
    for (path, auth) in [
        ("/api/music-songs", None),
        ("/api/music-songs/search?q=love&skip=0", None),
        ("/api/music-songs/list?skip=0", Some(wrong.as_str())),
        ("/api/music-songs/song/1", Some(wrong.as_str())),
    ] {
        let (status, headers, body) = send("GET", path, auth, "").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
        assert_eq!(
            headers
                .get(header::WWW_AUTHENTICATE)
                .and_then(|value| value.to_str().ok()),
            Some("Basic realm=\"music songs\""),
            "{path}"
        );
        assert_eq!(text(&body), "Log in to see your songs.", "{path}");
    }
}
