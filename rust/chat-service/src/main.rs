use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "chat-service", about = "Post and reply chat service")]
struct Cli {
    #[arg(long, env = "SURREALDB_URL")]
    surrealdb_url: String,
    #[arg(long, env = "SURREALDB_NAMESPACE")]
    surrealdb_namespace: String,
    #[arg(long, env = "SURREALDB_DATABASE")]
    surrealdb_database: String,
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
            let db = surrealdb::engine::any::connect(cli.surrealdb_url.as_str()).await?;
            db.use_ns(cli.surrealdb_namespace.as_str()).use_db(cli.surrealdb_database.as_str()).await?;
            chat_service::commands::serve::serve(db, &cli.user_url, port).await?;
        }
    }
    Ok(())
}
