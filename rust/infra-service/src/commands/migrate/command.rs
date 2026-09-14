pub fn migrate(service: &std::path::Path, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let src = service.join("src");
    let table = std::fs::read_dir(&src)?
        .flatten()
        .filter(|module| module.path().is_dir())
        .map(|module| module.file_name().to_string_lossy().into_owned())
        .filter(|module| name == module || name.starts_with(&format!("{module}_")))
        .max_by_key(|module| module.len());
    let workspace = service
        .canonicalize()?
        .parent()
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| format!("{}: no parent directory", service.display()))?;
    let next = std::fs::read_dir(&workspace)?
        .flatten()
        .map(|member| member.path().join("src"))
        .filter(|src| src.is_dir())
        .map(|src| Ok(std::iter::once(src.join("migrations")).chain(std::fs::read_dir(&src)?.flatten().map(|module| module.path().join("migrations")))))
        .collect::<Result<Vec<_>, std::io::Error>>()?
        .into_iter()
        .flatten()
        .filter(|migrations| migrations.is_dir())
        .map(std::fs::read_dir)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| file.file_name().to_string_lossy().get(..4)?.parse::<u32>().ok())
        .max()
        .ok_or_else(|| format!("{}: no numbered migration files", workspace.display()))?
        + 1;
    let migrations = match table {
        Some(table) => src.join(table).join("migrations"),
        None => src.join("migrations"),
    };
    std::fs::create_dir_all(&migrations)?;
    let path = migrations.join(format!("{next:04}_{name}.sql"));
    std::fs::write(&path, "")?;
    println!("{}", path.display());
    Ok(())
}
