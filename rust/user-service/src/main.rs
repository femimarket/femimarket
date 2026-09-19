use clap::{Parser, Subcommand};
use user_service::commands;

#[derive(Parser, Clone)]
#[command(name = "user-service", about = "User service")]
pub struct Cli {
    #[arg(long, env = "SURREALDB_URL")]
    pub surrealdb_url: String,
    #[arg(long, env = "SURREALDB_NAMESPACE")]
    pub surrealdb_namespace: String,
    #[arg(long, env = "SURREALDB_DATABASE")]
    pub surrealdb_database: String,
    #[command(flatten)]
    pub verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Clone)]
pub enum Command {
    Openapi,
    Serve {
        #[arg(long)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = <Cli as clap::Parser>::parse();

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

    match cli.command.clone() {
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", user_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { port } => {
            let db = surrealdb::engine::any::connect(cli.surrealdb_url.as_str()).await?;
            db.use_ns(cli.surrealdb_namespace.as_str()).use_db(cli.surrealdb_database.as_str()).await?;
            commands::serve::serve(db, port).await?;
        }
    }
    Ok(())
}
