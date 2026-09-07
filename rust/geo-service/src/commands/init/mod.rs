pub async fn init(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (client, connection) = tokio_postgres::connect(database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    let src = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let mut modules: Vec<_> = std::fs::read_dir(src)?.flatten().map(|module| module.path().join("migrations")).collect();
    modules.sort();
    for migrations in std::iter::once(src.join("migrations"))
        .chain(modules)
        .filter(|migrations| migrations.is_dir())
    {
        let mut files: Vec<_> = std::fs::read_dir(migrations)?
            .flatten()
            .map(|file| file.path())
            .filter(|file| file.extension().is_some_and(|extension| extension == "sql"))
            .collect();
        files.sort();
        for file in files {
            let result = client.batch_execute(&std::fs::read_to_string(&file)?).await;
            if !file.to_string_lossy().contains("optional") {
                result?;
            }
        }
    }
    println!("schema ready");
    Ok(())
}
