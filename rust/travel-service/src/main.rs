use chrono::NaiveDate;
use clap::{Parser, Subcommand};

use travel_service::commands;
use travel_service::travel::post::travel::TravelPostTravel;
use geo_service::postcodes::Coord;

#[derive(Parser, Clone)]
#[command(name = "travel-service", about = "Travel time engine")]
pub struct Cli {
    #[arg(long, env = "MOTIS_URL")]
    pub motis_url: String,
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
    Travel {
        #[arg(long, num_args = 2, value_delimiter = ',', required = true)]
        latlon: Vec<f64>,
        #[arg(long)]
        date: Option<NaiveDate>,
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
            println!("{}", travel_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { port } => {
            commands::serve::serve(&cli.motis_url, port).await?;
        }
        Command::Travel { latlon, date } => {
            let [from_lat, from_long, to_lat, to_long] = latlon[..] else {
                return Err(format!("expected --latlon as two lat,long values, got {latlon:?}").into());
            };
            let body = TravelPostTravel {
                from: Coord { lat: from_lat, long: from_long },
                to: Coord { lat: to_lat, long: to_long },
                date,
            };
            let times = commands::travel::command::travel(&cli.motis_url, body).await?;
            println!("{}", serde_json::to_string(&times)?);
        }
    }
    Ok(())
}
