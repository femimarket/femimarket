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
        #[arg(long, env = "DATABASE_PATH")]
        database_path: String,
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
        Command::Init { root_dir } => rust::commands::init::command::init(&root_dir).await,
        Command::Serve {
            database_path,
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
        } => {
            rust::commands::serve::command::serve(
                rust::db_service::graph::GraphDbService::new(database_path.as_str())?,
                rust::id_service::graph::GraphIdService::new(database_path.as_str(), std::sync::Arc::new(tokio::sync::Mutex::new(())))?,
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
            )
            .await
        }
    }
}
