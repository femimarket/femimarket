use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "geo-service", about = "Postcodes and the coordinates behind them")]
struct Cli {
    #[arg(long, env = "GEO_DATABASE_URL")]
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
        #[arg(long)]
        port: u16,
        #[arg(long, env = "USER_URL")]
        user_url: String,
    },
    Populate {
        #[command(subcommand)]
        source: Source,
    },
}

#[derive(Subcommand)]
enum Source {
    Osm {
        #[arg(long)]
        pbf: std::path::PathBuf,
        #[arg(long, value_enum, default_value_t = geo_service::country::Country::ZZ)]
        country: geo_service::country::Country,
    },
    Csv {
        #[arg(long, num_args = 1.., required = true)]
        files: Vec<std::path::PathBuf>,
        #[arg(long)]
        postcode: String,
        #[arg(long)]
        lat: String,
        #[arg(long)]
        long: String,
        #[arg(long, value_enum, default_value_t = geo_service::country::Country::ZZ)]
        country: geo_service::country::Country,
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
        Command::Init => geo_service::commands::init::init(&cli.database_url).await,
        Command::Openapi => geo_service::commands::openapi::openapi(),
        Command::Serve { port, user_url } => geo_service::commands::serve::serve(&cli.database_url, &user_url, port).await,
        Command::Populate { source } => match source {
            Source::Osm { pbf, country } => geo_service::commands::populate::osm::osm(&cli.database_url, &pbf, country).await,
            Source::Csv { files, postcode, lat, long, country } => {
                geo_service::commands::populate::csv::csv(&cli.database_url, &files, &postcode, &lat, &long, country).await
            }
        },
    }
}
