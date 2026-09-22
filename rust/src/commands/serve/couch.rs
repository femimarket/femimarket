use owo_colors::OwoColorize;
use tokio::io::AsyncBufReadExt;

pub async fn couch() -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
    let mut couchdb = tokio::process::Command::new("couchdb")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("couchdb: {error}"))?;
    let stdout = couchdb.stdout.take().ok_or("couchdb: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "couchdb  |".green());
        }
    });
    let stderr = couchdb.stderr.take().ok_or("couchdb: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "couchdb  |".green());
        }
    });
    let client = reqwest::Client::new();
    let started = std::time::Instant::now();
    loop {
        if let Ok(response) = client.get("http://127.0.0.1:5984/_up").send().await {
            if response.status().is_success() {
                break;
            }
        }
        if let Some(status) = couchdb.try_wait()? {
            return Err(format!("couchdb exited: {status}").into());
        }
        if started.elapsed() > std::time::Duration::from_secs(5) {
            return Err("127.0.0.1:5984: couchdb not up after 5 s".into());
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    tracing::info!("couchdb ready, pid {:?}", couchdb.id());
    Ok(couchdb)
}
