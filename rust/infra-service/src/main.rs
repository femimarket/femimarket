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
    Caddy {
        #[arg(long, env = "CADDYFILE")]
        caddyfile: std::path::PathBuf,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    Init {
        #[arg(long, env = "DATABASE_URL")]
        database_url: String,
        #[arg(long, env = "MATRIX_URL")]
        matrix_url: String,
        #[arg(long, env = "MATRIX_ORG")]
        matrix_org: String,
        #[arg(long, env = "MATRIX_ROOT")]
        matrix_root: String,
        #[arg(long, env = "MATRIX_TOKENS")]
        matrix_tokens: std::path::PathBuf,
        #[arg(long, env = "MATRIX_ADMIN_CLIENT_ID")]
        matrix_admin_client_id: std::path::PathBuf,
        #[arg(long, env = "MATRIX_ADMIN_CLIENT_SECRET")]
        matrix_admin_client_secret: std::path::PathBuf,
    },
    Migrate {
        #[arg(long)]
        service: std::path::PathBuf,
        #[arg(long)]
        name: String,
    },
    Serve {
        #[arg(long, env = "DATABASE_URL")]
        database_url: String,
        #[arg(long, env = "MOTIS_URL")]
        motis_url: String,
        #[arg(long, env = "UI_DATABASE_URL")]
        ui_database_url: String,
        #[arg(long, env = "LOCALISATION_DATABASE_URL")]
        localisation_database_url: String,
        #[arg(long, env = "GEO_DATABASE_URL")]
        geo_database_url: String,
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
        #[arg(long, env = "SURREAL_DATADIR")]
        surreal_datadir: std::path::PathBuf,
        #[arg(long, env = "FRPC_DIR")]
        frpc_dir: std::path::PathBuf,
        #[arg(long, env = "MATRIX_SERVICE_URL")]
        matrix_service_url: String,
        #[arg(long, env = "MATRIX_URL")]
        matrix_url: String,
        #[arg(long, env = "MATRIX_ORG")]
        matrix_org: String,
        #[arg(long, env = "MATRIX_ROOT")]
        matrix_root: String,
        #[arg(long, env = "MATRIX_TOKENS")]
        matrix_tokens: std::path::PathBuf,
        #[arg(long, env = "USER_URL")]
        user_url: String,
        #[arg(long, env = "CHAT_URL")]
        chat_url: String,
        #[arg(long, env = "PASSWORD")]
        password: String,
        #[arg(long, env = "MATRIX_PORT")]
        matrix_port: u16,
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
        Command::Caddy { caddyfile, out } => infra_service::commands::caddy::command::caddy(&caddyfile, &out),
        Command::Init {
            database_url,
            matrix_url,
            matrix_org,
            matrix_root,
            matrix_tokens,
            matrix_admin_client_id,
            matrix_admin_client_secret,
        } => {
            infra_service::commands::init::command::init(
                &database_url,
                &matrix_url,
                &matrix_org,
                &matrix_root,
                &matrix_tokens,
                &matrix_admin_client_id,
                &matrix_admin_client_secret,
            )
            .await
        }
        Command::Migrate { service, name } => infra_service::commands::migrate::command::migrate(&service, &name),
        Command::Serve {
            database_url,
            motis_url,
            ui_database_url,
            localisation_database_url,
            geo_database_url,
            web_dir,
            media_dir,
            wordpress,
            php_fpm,
            postgres_datadir,
            surreal_datadir,
            frpc_dir,
            matrix_service_url,
            matrix_url,
            matrix_org,
            matrix_root,
            matrix_tokens,
            user_url,
            chat_url,
            password,
            matrix_port,
        } => {
            infra_service::commands::serve::command::serve(
                &database_url,
                &motis_url,
                &ui_database_url,
                &localisation_database_url,
                &geo_database_url,
                &web_dir,
                &media_dir,
                &wordpress,
                &php_fpm,
                &postgres_datadir,
                &surreal_datadir,
                &frpc_dir,
                &matrix_service_url,
                &matrix_url,
                &matrix_org,
                &matrix_root,
                &matrix_tokens,
                &user_url,
                &chat_url,
                &password,
                matrix_port,
            )
            .await
        }
    }
}
