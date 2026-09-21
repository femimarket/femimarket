use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "chat-service", about = "Post and reply chat service")]
struct Cli {
    #[arg(long, env = "DATABASE_PATH")]
    database_path: String,
    #[arg(long, env = "USER_URL")]
    user_url: String,
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Openapi,
    Serve {
        #[arg(long)]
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
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", chat_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { port } => {
            chat_service::commands::serve::serve(
                db_service::graph::GraphDbService::new(cli.database_path.as_str())?,
                id_service::graph::GraphIdService::new(cli.database_path.as_str(), std::sync::Arc::new(tokio::sync::Mutex::new(())))?,
                &cli.user_url,
                port,
            )
            .await?;
        }
    }
    Ok(())
}
