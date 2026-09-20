use utoipa::OpenApi;

struct Kotlin {
    service: &'static str,
    package_name: &'static str,
    openapi: utoipa::openapi::OpenApi,
    type_mappings: &'static [&'static str],
    import_mappings: &'static [&'static str],
}

pub async fn kotlin() -> Result<(), Box<dyn std::error::Error>> {
    futures::future::try_join_all([
        Kotlin {
            service: "care-service",
            package_name: "market.femi.care",
            openapi: care_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &["DateTime=Instant"],
            import_mappings: &["Instant=kotlin.time.Instant"],
        },
        Kotlin {
            service: "match-service",
            package_name: "market.femi.match",
            openapi: match_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &[],
            import_mappings: &[],
        },
        Kotlin {
            service: "ui-service",
            package_name: "market.femi.ui",
            openapi: ui_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &[],
            import_mappings: &[],
        },
        Kotlin {
            service: "music-service",
            package_name: "market.femi.music",
            openapi: music_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &[],
            import_mappings: &[],
        },
        Kotlin {
            service: "user-service",
            package_name: "market.femi.user",
            openapi: user_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &["DateTime=Instant"],
            import_mappings: &["Instant=kotlin.time.Instant"],
        },
        Kotlin {
            service: "chat-service",
            package_name: "market.femi.chat",
            openapi: chat_service::commands::serve::ApiDoc::openapi(),
            type_mappings: &["DateTime=Instant"],
            import_mappings: &["Instant=kotlin.time.Instant"],
        },
    ]
    .map(|Kotlin { service, package_name, openapi, type_mappings, import_mappings }| async move {
        let spec = format!("{}/../target/{service}-openapi.json", env!("CARGO_MANIFEST_DIR"));
        std::fs::write(&spec, openapi.to_pretty_json()?)?;
        let status = tokio::process::Command::new("openapi-generator")
            .args([
                "generate",
                "-i",
                spec.as_str(),
                "-g",
                "kotlin",
                "--library",
                "multiplatform",
                "--skip-validate-spec",
                "-o",
                format!("{}/../../app/shared/build/generated/source/{service}", env!("CARGO_MANIFEST_DIR")).as_str(),
                "--package-name",
                package_name,
                "--global-property",
                "models,apis,supportingFiles",
                "--additional-properties",
                "dateLibrary=kotlinx-datetime,useCoroutines=true,omitGradleWrapper=true,modelPropertyNaming=original",
                "--type-mappings",
                [&["binary=kotlin.String", "UUID=String", "File=ByteArray"][..], type_mappings].concat().join(",").as_str(),
            ])
            .args(import_mappings.iter().flat_map(|import_mapping| ["--import-mappings", import_mapping]))
            .status()
            .await?;
        status.success().then_some(()).ok_or_else(|| format!("openapi-generator {service}: {status}"))?;
        Ok::<(), Box<dyn std::error::Error>>(())
    }))
    .await?;
    Ok(())
}
