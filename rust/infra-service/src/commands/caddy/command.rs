pub fn caddy(caddyfile: &std::path::Path, out: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let caddyfile = std::fs::read_to_string(caddyfile)?;
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("Caddyfile"), &caddyfile)?;
    print!("{caddyfile}");
    Ok(())
}
