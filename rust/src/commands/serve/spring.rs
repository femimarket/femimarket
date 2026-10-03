use super::*;
pub fn spring(dir: &std::path::Path) -> Result<tokio::process::Child, &'static str> {
    let mut spring = tokio::process::Command::new("npm")
        .args(["start"])
        .current_dir(dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            tracing::error!(% error, "spring");
            "spring could not be started"
        })?;
    let stdout = spring.stdout.take().ok_or("spring: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "spring   |".bright_magenta());
        }
    });
    let stderr = spring.stderr.take().ok_or("spring: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "spring   |".bright_magenta());
        }
    });
    Ok(spring)
}
