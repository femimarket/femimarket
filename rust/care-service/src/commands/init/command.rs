use mysql_async::prelude::*;

pub async fn init(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pool = mysql_async::Pool::new(database_url);
    let mut conn = pool.get_conn().await?;
    let src = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let mut files: Vec<_> = std::iter::once(src.join("migrations"))
        .chain(std::fs::read_dir(src)?.flatten().map(|module| module.path().join("migrations")))
        .filter(|migrations| migrations.is_dir())
        .map(std::fs::read_dir)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .flatten()
        .map(|file| file.path())
        .filter(|file| file.extension().is_some_and(|extension| extension == "sql"))
        .collect();
    files.sort_by_key(|file| file.file_name().map(|name| name.to_os_string()));
    for file in files {
        tracing::info!("migration {}", file.display());
        let result = conn.query_drop(std::fs::read_to_string(&file)?).await;
        if !file.to_string_lossy().contains("optional") {
            result?;
        } else if let Err(error) = result {
            tracing::warn!("optional migration {} failed: {error}", file.display());
        }
    }
    drop(conn);
    pool.disconnect().await?;
    println!("schema ready");
    Ok(())
}
