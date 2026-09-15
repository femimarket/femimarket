use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "chat-service", about = "Post and reply chat service")]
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
        #[arg(long, env = "MATRIX_SERVICE_URL")]
        matrix_service_url: String,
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
        Command::Init => {
            chat_service::commands::init::command::init(&cli.database_url).await?;
        }
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", chat_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { matrix_service_url, port } => {
            chat_service::commands::serve::serve(&cli.database_url, &matrix_service_url, port).await?;
        }
    }
    Ok(())
}
