use clap::{Parser, Subcommand};
use matrix_sdk::ruma::{OwnedRoomId, OwnedUserId};

#[derive(Parser)]
#[command(name = "chat-service", about = "Matrix chat SDK bot")]
struct Cli {
    #[arg(long, env = "DATABASE_URL")]
    database_url: String,
    #[arg(long, env = "MATRIX_URL")]
    matrix_url: String,
    #[arg(long, env = "CHAT_ROOM_ID")]
    room_id: OwnedRoomId,
    #[arg(long, env = "CHAT_ACCESS_TOKEN")]
    access_token: String,
    #[arg(long, env = "CHAT_BOT_ID")]
    bot_id: OwnedUserId,
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init,
    Serve,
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
        Command::Serve => {
            let access_token = tokio::fs::read_to_string(&cli.access_token).await?;
            chat_service::commands::serve::command::serve(&cli.database_url, &cli.matrix_url, cli.room_id, access_token, cli.bot_id).await?;
        }
    }
    Ok(())
}
