use utoipa::OpenApi;

struct Rust {
    service: &'static str,
    package_name: &'static str,
    openapi: utoipa::openapi::OpenApi,
}

pub async fn rust() -> Result<(), Box<dyn std::error::Error>> {
    for Rust { service, package_name, openapi } in [
        Rust {
            service: "user-service",
            package_name: "user-client",
            openapi: user_service::commands::serve::ApiDoc::openapi(),
        },
        Rust {
            service: "geo-service",
            package_name: "geo-client",
            openapi: geo_service::commands::serve::ApiDoc::openapi(),
        },
        Rust {
            service: "travel-service",
            package_name: "travel-client",
            openapi: travel_service::commands::serve::ApiDoc::openapi(),
        },
        Rust {
            service: "chat-service",
            package_name: "chat-client",
            openapi: chat_service::commands::serve::ApiDoc::openapi(),
        },
    ] {
        let spec = format!("{}/../target/{service}-openapi.json", env!("CARGO_MANIFEST_DIR"));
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
                format!("{}/../{service}/client", env!("CARGO_MANIFEST_DIR")).as_str(),
                "--additional-properties",
                format!("packageName={package_name}").as_str(),
            ])
            .status()
            .await?;
        status.success().then_some(()).ok_or_else(|| format!("openapi-generator {package_name}: {status}"))?;
    }
    Ok(())
}
