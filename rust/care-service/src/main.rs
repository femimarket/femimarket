use care_service::commands::get_clients::get_clients;
use care_service::commands::get_staffs::get_staffs;
use care_service::sync_travel_times;
use care_service::users::Availability;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "care-service", about = "Rota database schema service")]
struct Cli {
    #[arg(long, env = "DATABASE_URL")]
    database_url: String,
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
    GetStaffs {
        #[arg(long, env = "ROUNDSYS_REGION")]
        region: String,
        #[arg(long, env = "ROUNDSYS_VERSION")]
        rockstar_version: String,
        #[arg(long, env = "ROUNDSYS_COOKIE")]
        cookie: String,
    },
    GetClients {
        #[arg(long, env = "ROUNDSYS_REGION")]
        region: String,
        #[arg(long, env = "ROUNDSYS_VERSION")]
        rockstar_version: String,
        #[arg(long, env = "ROUNDSYS_COOKIE")]
        cookie: String,
    },
    SyncTravelTimes {
        #[arg(long)]
        from_date: String,
        #[arg(long)]
        to_date: String,
        #[arg(long)]
        server: String,
    },
    Solve {
        #[arg(long)]
        rota_id: i32,
        #[arg(long, default_value_t = 300)]
        max_seconds: i64,
        #[arg(long)]
        travel_times: String,
    },
    PublishPostcodes,
    PublishRota {
        #[arg(long)]
        rota_id: i32,
        #[arg(long, env = "ROUNDSYS_REGION")]
        region: String,
        #[arg(long, env = "ROUNDSYS_VERSION")]
        rockstar_version: String,
        #[arg(long, env = "ROUNDSYS_COOKIE")]
        cookie: String,
        #[arg(long)]
        go: bool,
    },
    Serve {
        #[arg(long)]
        port: u16,
    },
    Rota {
        #[command(subcommand)]
        command: RotaCommand,
    },
}

#[derive(Subcommand)]
enum RotaCommand {
    Solve {
        #[arg(long, env = "GEO_DATABASE_URL")]
        geo_database_url: String,
        #[arg(long, env = "MOTIS_URL")]
        motis_url: String,
        #[arg(long)]
        parent_id: i64,
        #[arg(long, value_enum, num_args = 1.., required = true)]
        availability: Vec<Availability>,
    },
    Publish {
        #[arg(long, env = "GEO_DATABASE_URL")]
        geo_database_url: String,
        #[arg(long, env = "MOTIS_URL")]
        motis_url: String,
        #[arg(long)]
        parent_id: i64,
        #[arg(long, value_enum, num_args = 1.., required = true)]
        availability: Vec<Availability>,
        #[arg(long)]
        user_id: i64,
        #[arg(long)]
        note: String,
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

    let database_url = cli.database_url;
    match cli.command {
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", care_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::GetStaffs {
            region,
            rockstar_version,
            cookie,
        } => {
            get_staffs(&database_url, &region, &rockstar_version, &cookie).await?;
        }
        Command::GetClients {
            region,
            rockstar_version,
            cookie,
        } => {
            get_clients(&database_url, &region, &rockstar_version, &cookie).await?;
        }
        Command::SyncTravelTimes { from_date, to_date, server } => {
            sync_travel_times(&server, &from_date, &to_date).await?;
        }
        Command::Solve { rota_id, max_seconds, travel_times } => {
            care_service::commands::solve::solve(&database_url, rota_id, max_seconds, &travel_times)
                .await?;
        }
        Command::PublishPostcodes => {
            care_service::commands::publish_postcodes::publish_postcodes(&database_url)
                .await?;
        }
        Command::PublishRota { rota_id, region, rockstar_version, cookie, go } => {
            care_service::commands::publish_rota::publish_rota(
                &database_url, rota_id, &region, &rockstar_version, &cookie, go).await?;
        }
        Command::Serve { port } => {
            let db = surrealdb::engine::any::connect(cli.surrealdb_url.as_str()).await?;
            db.use_ns(cli.surrealdb_namespace.as_str()).use_db(cli.surrealdb_database.as_str()).await?;
            care_service::commands::serve::serve(db, &cli.user_url, port).await?;
        }
        Command::Rota { command } => {
            let db = surrealdb::engine::any::connect(cli.surrealdb_url.as_str()).await?;
            db.use_ns(cli.surrealdb_namespace.as_str()).use_db(cli.surrealdb_database.as_str()).await?;
            match command {
                RotaCommand::Solve { geo_database_url, motis_url, parent_id, availability } => {
                    care_service::commands::rota::solve::command::rota(&db_service::surreal::SurrealDbService::new(db), &geo_database_url, &motis_url, parent_id, availability)
                        .await
                        .map_err(|error| error as Box<dyn std::error::Error>)?;
                }
                RotaCommand::Publish { geo_database_url, motis_url, parent_id, availability, user_id, note } => {
                    let started = std::time::Instant::now();
                    let solved = care_service::commands::rota::solve::command::rota(&db_service::surreal::SurrealDbService::new(db.clone()), &geo_database_url, &motis_url, parent_id, availability)
                        .await
                        .map_err(|error| error as Box<dyn std::error::Error>)?;
                    println!(
                        "{}",
                        serde_json::to_string(
                            &care_service::commands::rota::publish::command::publish(
                                &db_service::surreal::SurrealDbService::new(db.clone()),
                                &mut id_service::surreal::SurrealIdService::new(db, std::sync::Arc::new(tokio::sync::Mutex::new(()))),
                                user_id,
                                Some(started.elapsed().as_secs_f64()),
                                note,
                                &solved,
                            )
                            .await
                            .map_err(|error| error as Box<dyn std::error::Error>)?
                        )?
                    );
                }
            }
        }
    }
    Ok(())
}
