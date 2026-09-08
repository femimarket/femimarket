use owo_colors::OwoColorize;
use tokio::io::AsyncBufReadExt;

pub async fn surrealdb(datadir: &std::path::Path) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut surreal = tokio::process::Command::new("surreal")
        .args(["start", "-b", "0.0.0.0:9003", "surrealkv://femi-db", "--unauthenticated"])
        .current_dir(datadir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("surreal: {error}"))?;
    let stdout = surreal.stdout.take().ok_or("surreal: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "surreal  |".yellow());
        }
    });
    let stderr = surreal.stderr.take().ok_or("surreal: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "surreal  |".yellow());
        }
    });
    let client = reqwest::Client::new();
    let started = std::time::Instant::now();
    loop {
        if let Ok(response) = client.get("http://127.0.0.1:9003/health").send().await {
            if response.status().is_success() {
                break;
            }
        }
        if let Some(status) = surreal.try_wait()? {
            return Err(format!("surreal exited: {status}").into());
        }
        if started.elapsed() > std::time::Duration::from_secs(5) {
            return Err("127.0.0.1:9003: surreal not healthy after 5 s".into());
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    tracing::info!("surreal ready, pid {:?}", surreal.id());
    Ok(surreal)
}
