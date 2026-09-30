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
        #[arg(long, env = "MOTIS_URL")]
        motis_url: String,
        #[arg(long, env = "UI_DATABASE_URL")]
        ui_database_url: String,
        #[arg(long, env = "LOCALISATION_DATABASE_URL")]
        localisation_database_url: String,
        #[arg(long, env = "GEO_DATABASE_URL")]
        geo_database_url: String,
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
        #[arg(long, env = "WEIGHT_SOLVER_MAX_SECONDS")]
        weight_solver_max_seconds: i32,
        #[arg(long, env = "WEIGHT_SOLVER_WORKERS")]
        weight_solver_workers: i32,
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
        Command::Init { root_dir } => rust::commands::build_web::command::command(&root_dir).await,
        Command::Serve {
            database_dir,
            database_capacity_bytes,
            motis_url,
            ui_database_url,
            localisation_database_url,
            geo_database_url,
            user_url,
            web_dir,
            media_dir,
            wordpress,
            php_fpm,
            postgres_datadir,
            frpc_dir,
            weight_solver_max_seconds,
            weight_solver_workers,
        } => {
            rust::commands::serve::command::command(
                rust::commands::serve::route::route,
                rust::file::FileDbService::new(&database_dir, database_capacity_bytes).await?,
                &motis_url,
                &ui_database_url,
                &localisation_database_url,
                &geo_database_url,
                &user_url,
                &web_dir,
                &media_dir,
                &wordpress,
                &php_fpm,
                &postgres_datadir,
                &frpc_dir,
                weight_solver_max_seconds,
                weight_solver_workers,
            )
            .await
        }
        Command::InitGeo { database_dir, database_capacity_bytes, files, postcode, lat, long, country } => {
            rust::commands::init_geo::command::command(
                &rust::file::FileDbService::new(&database_dir, database_capacity_bytes).await?,
                &files,
                &postcode,
                &lat,
                &long,
                country,
            )
            .await
        }
    }
}
