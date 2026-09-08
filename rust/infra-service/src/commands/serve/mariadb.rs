use owo_colors::OwoColorize;
use tokio::io::AsyncBufReadExt;

pub async fn mariadb(datadir: &std::path::Path, database_url: &str) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut mariadb = tokio::process::Command::new("mariadbd")
        .arg(format!("--datadir={}", datadir.display()))
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("mariadbd: {error}"))?;
    let stderr = mariadb.stderr.take().ok_or("mariadbd: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "mariadb  |".magenta());
        }
    });
    let started = std::time::Instant::now();
    loop {
        match mysql_async::Conn::from_url(database_url).await {
            Ok(conn) => {
                conn.disconnect().await?;
                break;
            }
            Err(_) => {
                if let Some(status) = mariadb.try_wait()? {
                    return Err(format!("mariadbd exited: {status}").into());
                }
                if started.elapsed() > std::time::Duration::from_secs(5) {
                    return Err(format!("{database_url}: mariadb not accepting connections after 5 s").into());
                }
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
        }
    }
    tracing::info!("mariadb ready, pid {:?}", mariadb.id());
    Ok(mariadb)
}
