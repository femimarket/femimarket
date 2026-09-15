use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "matrix-service", about = "Matrix bridge for chat posts and replies")]
struct Cli {
    #[arg(long, env = "DATABASE_URL")]
    database_url: String,
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init,
    Openapi,
    Serve {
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
        port: u16,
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
        Command::Init => {
            matrix_service::commands::init::command::init(&cli.database_url).await?;
        }
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", matrix_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { matrix_url, matrix_org, matrix_root, matrix_tokens, user_url, chat_url, password, port } => {
            matrix_service::commands::serve::serve(
                &cli.database_url,
                &matrix_url,
                &matrix_org,
                &matrix_root,
                &matrix_tokens,
                &user_url,
                &chat_url,
                &password,
                port,
            )
            .await?;
        }
    }
    Ok(())
}
