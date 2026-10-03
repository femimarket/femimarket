use super::*;
pub fn phpfm(
    wordpress: &std::path::Path,
) -> Result<tokio::process::Child, &'static str> {
    let mut phpfm = tokio::process::Command::new("/opt/homebrew/opt/php/sbin/php-fpm")
        .arg("-F")
        .current_dir(wordpress)
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            tracing::error!(% error, "php-fpm");
            "php-fpm could not be started"
        })?;
    let stderr = phpfm.stderr.take().ok_or("php-fpm: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "php-fpm  |".blue());
        }
    });
    Ok(phpfm)
}
