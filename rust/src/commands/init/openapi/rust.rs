use utoipa::OpenApi;

struct Rust {
    service: &'static str,
    package_name: &'static str,
    openapi: utoipa::openapi::OpenApi,
}

pub async fn rust(root_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    for Rust { service, package_name, openapi } in [
        Rust {
            service: "geo-service",
            package_name: "geo-client",
            openapi: geo_service::commands::serve::ApiDoc::openapi(),
        },
        Rust {
            service: "travel-service",
            package_name: "travel-client",
            openapi: crate::travel::ApiDoc::openapi(),
        },
    ] {
        let spec = format!("{}/rust/target/{service}-openapi.json", root_dir.display());
        std::fs::write(&spec, openapi.to_pretty_json()?)?;
        let status = tokio::process::Command::new("openapi-generator")
            .args([
                "generate",
                "-i",
                spec.as_str(),
                "-g",
                "rust",
                "--skip-validate-spec",
                "-o",
                format!("{}/rust/{service}/client", root_dir.display()).as_str(),
                "--additional-properties",
                format!("packageName={package_name}").as_str(),
            ])
            .status()
            .await?;
        status.success().then_some(()).ok_or_else(|| format!("openapi-generator {package_name}: {status}"))?;
    }
    Ok(())
}
