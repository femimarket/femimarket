// The splash page's own rules, read from rust/src/splash/index.hcl.
const PAGE: &str = include_str!("../src/splash/index.hcl");

#[test]
fn the_splash_page_parses() {
    let mut out = Vec::new();
    rust::core::hcl::command(PAGE, &mut out).expect("index.hcl parses");
}

fn values(field: &str) -> Vec<&str> {
    PAGE.split(&format!("{field} = \"")).skip(1).filter_map(|rest| rest.split('"').next()).filter(|value| value.contains('.')).collect()
}

#[test]
fn no_two_apps_in_index_hcl_share_an_icon() {
    let icons = values("icon");
    let mut unique = icons.clone();
    unique.sort_unstable();
    unique.dedup();
    assert!(!icons.is_empty() && unique.len() == icons.len(), "{icons:?}");
}

#[test]
fn no_two_apps_in_index_hcl_share_a_video() {
    let videos = values("video");
    let mut unique = videos.clone();
    unique.sort_unstable();
    unique.dedup();
    assert!(!videos.is_empty() && unique.len() == videos.len(), "{videos:?}");
}

#[test]
fn every_event_kind_the_page_writes_is_a_known_log_kind() {
    use rust::splash::blob::log::Log;
    let kinds: Vec<u8> = PAGE
        .split("94, 1, ")
        .skip(1)
        .filter_map(|rest| rest.split(')').next()?.trim().parse().ok())
        .collect();
    assert!(!kinds.is_empty());
    for kind in kinds {
        assert!((Log::KIND_OPENED..=Log::KIND_VIDEO_FAILED).contains(&kind), "kind {kind}");
    }
}
