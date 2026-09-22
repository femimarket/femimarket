use owo_colors::OwoColorize;
use tokio::io::AsyncBufReadExt;

pub async fn postgres(datadir: &std::path::Path, database_url: &str) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut postgres = tokio::process::Command::new("postgres")
        .arg("-D")
        .arg(datadir)
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("postgres: {error}"))?;
    let stderr = postgres.stderr.take().ok_or("postgres: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "postgres |".cyan());
        }
    });
    let started = std::time::Instant::now();
    while tokio_postgres::connect(database_url, tokio_postgres::NoTls).await.is_err() {
        if let Some(status) = postgres.try_wait()? {
            return Err(format!("postgres exited: {status}").into());
        }
        if started.elapsed() > std::time::Duration::from_secs(5) {
            return Err(format!("{database_url}: postgres not accepting connections after 5 s").into());
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    tracing::info!("postgres ready, pid {:?}", postgres.id());
    Ok(postgres)
}
