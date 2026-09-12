use clap::{Parser, Subcommand};
use matrix_service::commands;

#[derive(Parser, Clone)]
#[command(name = "matrix-service", about = "Matrix service")]
pub struct Cli {
    #[arg(long, env = "DATABASE_URL")]
    pub database_url: String,
    #[arg(long, env = "MATRIX_URL")]
    pub matrix_url: String,
    #[command(flatten)]
    pub verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Clone)]
pub enum Command {
    Init,
    Openapi,
    Serve {
        #[arg(long)]
        port: u16,
    },
    Auth {
        #[arg(long, env = "AUTH_DIR")]
        auth_dir: std::path::PathBuf,
        #[arg(long, env = "CLIENT_URI")]
        client_uri: reqwest::Url,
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
        Command::Init => {
            use mysql_async::prelude::*;
            let pool = mysql_async::Pool::new(cli.database_url.as_str());
            let mut conn = pool.get_conn().await?;
            let src = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
            for migrations in std::iter::once(src.join("migrations"))
                .chain(std::fs::read_dir(src)?.flatten().map(|module| module.path().join("migrations")))
                .filter(|migrations| migrations.is_dir())
            {
                let mut files: Vec<_> = std::fs::read_dir(migrations)?
                    .flatten()
                    .map(|file| file.path())
                    .filter(|file| file.extension().is_some_and(|extension| extension == "sql"))
                    .collect();
                files.sort();
                for file in files {
                    conn.query_drop(std::fs::read_to_string(file)?).await?;
                }
            }
            drop(conn);
            pool.disconnect().await?;
            println!("schema ready");
        }
        Command::Openapi => {
            use utoipa::OpenApi;
            println!("{}", matrix_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve { port } => {
            commands::serve::serve(&cli.database_url, &cli.matrix_url, port).await?;
        }
        Command::Auth { auth_dir, client_uri } => {
            commands::auth::command::auth(&cli.matrix_url, &auth_dir, client_uri).await?;
        }
    }
    Ok(())
}
