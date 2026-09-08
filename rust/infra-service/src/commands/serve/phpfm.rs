use owo_colors::OwoColorize;
use tokio::io::AsyncBufReadExt;

pub fn phpfm(wordpress: &std::path::Path) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut phpfm = tokio::process::Command::new("/opt/homebrew/opt/php/sbin/php-fpm")
        .arg("-F")
        .current_dir(wordpress)
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("php-fpm: {error}"))?;
    let stderr = phpfm.stderr.take().ok_or("php-fpm: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "php-fpm  |".blue());
        }
    });
    Ok(phpfm)
}
