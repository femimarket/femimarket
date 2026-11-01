use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "wordpress-service",
    about = "The WordPress site, served from its folder through php-fpm"
)]
struct Cli {
    #[arg(long, env = "WORDPRESS")]
    wordpress: std::path::PathBuf,
    #[arg(long, env = "PHP_FPM")]
    php_fpm: String,
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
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
        Command::Serve { port } => {
            wordpress_service::commands::serve::serve(&cli.wordpress, &cli.php_fpm, port).await
        }
    }
}
