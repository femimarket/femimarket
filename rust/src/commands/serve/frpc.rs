use super::*;
pub fn frpc(dir: &std::path::Path) -> Result<tokio::process::Child, &'static str> {
    let mut frpc = tokio::process::Command::new("frpc")
        .args(["-c", "femi.toml"])
        .current_dir(dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            tracing::error!(% error, "frpc");
            "frpc could not be started"
        })?;
    let stdout = frpc.stdout.take().ok_or("frpc: no stdout")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "frpc     |".white());
        }
    });
    let stderr = frpc.stderr.take().ok_or("frpc: no stderr")?;
    tokio::spawn(async move {
        let mut lines = tokio::io::BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("{} {line}", "frpc     |".white());
        }
    });
    Ok(frpc)
}
