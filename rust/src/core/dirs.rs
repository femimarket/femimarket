// The platform's folders for every app, from the directories crate, made once on first use: config holds authbasic,
// the certificates and the per-app config files, data a folder per app for its tables, cache the web app (macOS puts
// config and data both in ~/Library/Application Support/market.femi.thebestapps, Linux in ~/.config/thebestapps and
// ~/.local/share/thebestapps).
pub static DIRS: std::sync::LazyLock<directories::ProjectDirs> = std::sync::LazyLock::new(|| {
    directories::ProjectDirs::from("market", "femi", "thebestapps").expect("this user has no home folder")
});

// The authbasic file in the config folder, the Basic logins every app checks against, one `name password` line each.
pub static AUTHBASIC: std::sync::LazyLock<std::path::PathBuf> =
    std::sync::LazyLock::new(|| DIRS.config_dir().join("authbasic"));
