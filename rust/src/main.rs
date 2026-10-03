use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "infra-service", about = "Runs and configures the machine's services")]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init {
        #[arg(long, env = "ROOT_DIR")]
        root_dir: std::path::PathBuf,
    },
    Serve {
        #[arg(long, env = "DATABASE_DIR")]
        database_dir: String,
        #[arg(long, env = "DATABASE_CAPACITY_BYTES")]
        database_capacity_bytes: u64,
        #[arg(long, env = "UI_DATABASE_URL")]
        ui_database_url: String,
        #[arg(long, env = "LOCALISATION_DATABASE_URL")]
        localisation_database_url: String,
        #[arg(long, env = "USER_URL")]
        user_url: String,
        #[arg(long, env = "WEB_DIR")]
        web_dir: std::path::PathBuf,
        #[arg(long, env = "MEDIA_DIR")]
        media_dir: std::path::PathBuf,
        #[arg(long, env = "WORDPRESS")]
        wordpress: std::path::PathBuf,
        #[arg(long, env = "PHP_FPM")]
        php_fpm: String,
        #[arg(long, env = "POSTGRES_DATADIR")]
        postgres_datadir: std::path::PathBuf,
        #[arg(long, env = "FRPC_DIR")]
        frpc_dir: std::path::PathBuf,
        #[arg(long, env = "ANTHROPIC_URL")]
        anthropic_url: String,
        #[arg(long, env = "ANTHROPIC_API_KEY", default_value = "", value_parser = |path: &str| Ok::<_, std::convert::Infallible>(std::path::PathBuf::from(path)))]
        anthropic_api_key: std::path::PathBuf,
        #[arg(long, env = "ANTHROPIC_MODEL")]
        anthropic_model: String,
    },
    BuildUi {
        #[arg(long, env = "DATABASE_DIR", value_parser = |dir: &str| { let mut database_dir = [0u8; 1024]; database_dir.get_mut(..dir.len()).ok_or("DATABASE_DIR is longer than 1024 bytes")?.copy_from_slice(dir.as_bytes()); Ok::<_, &str>(database_dir) })]
        database_dir: [u8; 1024],
        #[arg(long, env = "DATABASE_CAPACITY_BYTES")]
        database_capacity_bytes: u64,
        #[arg(long, env = "MEDIA_DIR")]
        media_dir: std::path::PathBuf,
        #[arg(long, env = "UI_DIR")]
        ui_dir: std::path::PathBuf,
        #[arg(long, env = "UI_PUBLIC", value_parser = |names: &str| { let mut ui_public = [0u8; 1024]; ui_public.get_mut(..names.len()).ok_or("UI_PUBLIC is longer than 1024 bytes")?.copy_from_slice(names.as_bytes()); Ok::<_, &str>(ui_public) })]
        ui_public: [u8; 1024],
        #[arg(long, env = "ASSET_DIR")]
        asset_dir: std::path::PathBuf,
    },
    InitGeo {
        #[arg(long, env = "DATABASE_DIR")]
        database_dir: String,
        #[arg(long, env = "DATABASE_CAPACITY_BYTES")]
        database_capacity_bytes: u64,
        #[arg(long, env = "INIT_GEO_FILES", required = true, num_args = 1.., value_delimiter = ',')]
        files: Vec<std::path::PathBuf>,
        #[arg(long, env = "INIT_GEO_POSTCODE")]
        postcode: String,
        #[arg(long, env = "INIT_GEO_LAT")]
        lat: String,
        #[arg(long, env = "INIT_GEO_LON")]
        long: String,
        #[arg(long, env = "INIT_GEO_COUNTRY", value_parser = |country: &str| <[u8; 2]>::try_from(country.as_bytes()).map_err(|_| format!("country {country:?} is not 2 bytes")))]
        country: [u8; 2],
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let log_level = cli.verbosity.log_level_filter().to_string().to_lowercase();
    let filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive(log_level.parse()?)
        .from_env_lossy();
    let f = tracing_subscriber::fmt::layer().compact().with_span_events(
        tracing_subscriber::fmt::format::FmtSpan::NEW
            | tracing_subscriber::fmt::format::FmtSpan::CLOSE,
    );
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    tracing_subscriber::registry().with(filter).with(f).init();

    match cli.command {
        Command::Init { root_dir } => Ok(rust::commands::build_web::command::command(&root_dir).await?),
        Command::Serve {
            database_dir,
            database_capacity_bytes,
            ui_database_url,
            localisation_database_url,
            user_url,
            web_dir,
            media_dir,
            wordpress,
            php_fpm,
            postgres_datadir,
            frpc_dir,
            anthropic_url,
            anthropic_api_key,
            anthropic_model,
        } => {
            let anthropic_api_key_text = match anthropic_api_key.as_os_str().is_empty() {
                true => String::new(),
                false => std::fs::read_to_string(&anthropic_api_key)?,
            };
            rust::commands::serve::command::command(
                rust::commands::serve::route::route,
                rust::file::FileDbService::new(&database_dir, "64care", database_capacity_bytes).await?,
                rust::file::FileDbService::new(&database_dir, "64music", database_capacity_bytes).await?,
                rust::file::FileDbService::new(&database_dir, "64timesheet", database_capacity_bytes).await?,
                &ui_database_url,
                &localisation_database_url,
                &user_url,
                &web_dir,
                &media_dir,
                &wordpress,
                &php_fpm,
                &postgres_datadir,
                &frpc_dir,
                &anthropic_url,
                anthropic_api_key_text.trim(),
                &anthropic_model,
            )
            .await?;
            Ok(())
        }
        Command::BuildUi { database_dir, database_capacity_bytes, media_dir, ui_dir, ui_public, asset_dir } => {
            let mut care_media = [0u8; 1024];
            let mut unwritten = &mut care_media[..];
            std::io::Write::write_fmt(&mut unwritten, format_args!("{}/care", media_dir.display())).map_err(|_| "MEDIA_DIR/care is longer than 1024 bytes")?;
            let written = 1024 - unwritten.len();
            rust::commands::init_ui::command::command(
                &rust::file::FileDbService::new(std::str::from_utf8(&database_dir)?.trim_end_matches('\0'), "64care", database_capacity_bytes).await?,
                std::str::from_utf8(&care_media[..written])?,
                &ui_dir,
                std::str::from_utf8(&ui_public)?.trim_end_matches('\0'),
                &asset_dir,
            )
            .await?;
            Ok(())
        }
        Command::InitGeo { database_dir, database_capacity_bytes, files, postcode, lat, long, country } => {
            rust::commands::init_geo::command::command(
                &rust::file::FileDbService::new(&database_dir, "64care", database_capacity_bytes).await?,
                &files,
                &postcode,
                &lat,
                &long,
                country,
            )
            .await?;
            Ok(())
        }
    }
}
