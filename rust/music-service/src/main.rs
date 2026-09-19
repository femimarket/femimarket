use clap::{Parser, Subcommand};
use music_service::commands;

#[derive(Parser, Clone)]
#[command(name = "music-service", about = "Music service")]
pub struct Cli {
    #[arg(long, env = "SURREALDB_URL")]
    pub surrealdb_url: String,
    #[arg(long, env = "SURREALDB_NAMESPACE")]
    pub surrealdb_namespace: String,
    #[arg(long, env = "SURREALDB_DATABASE")]
    pub surrealdb_database: String,
    #[arg(long, env = "MATRIX_URL")]
    pub matrix_url: String,
    #[arg(long, env = "FS_URL")]
    pub fs_url: String,
    #[arg(long, env = "USER_URL")]
    pub user_url: String,
    #[command(flatten)]
    pub verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Clone)]
pub enum Command {
    Openapi,
    Serve {
        #[arg(long,)]
        web_dir: String,
        #[arg(long,)]
        alibaba_studio_api: String,
        #[arg(long,)]
        alibaba_studio_base: String,
        #[arg(long,)]
        fal_key: String,
        #[arg(long,)]
        comfy_key: String,
        #[arg(long,)]
        ngrok_ai: String,
        #[arg(long,)]
        ngrok_ai_url: String,
        #[arg(long,)] qwen_asr_0_6b_dir: String,
        #[arg(long,)] comfy_ltx2_3a2v_workflow: String,
        #[arg(long,)] comfy_flux2_klein_i2i_workflow: String,
        #[arg(long,)] comfy_flux2_dev_i2i_workflow: String,
        #[arg(long,)] sslpub: String,
        #[arg(long,)] sslpriv: String,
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
            println!("{}", music_service::commands::serve::ApiDoc::openapi().to_pretty_json()?);
        }
        Command::Serve {
            web_dir,
            alibaba_studio_api,
            alibaba_studio_base,
            fal_key,
            comfy_key,
            ngrok_ai,
            ngrok_ai_url,
            qwen_asr_0_6b_dir,
            comfy_ltx2_3a2v_workflow,
            comfy_flux2_klein_i2i_workflow,
            comfy_flux2_dev_i2i_workflow,
            sslpub,
            sslpriv,
        } => {
            let db = surrealdb::engine::any::connect(cli.surrealdb_url.as_str()).await?;
            db.use_ns(cli.surrealdb_namespace.as_str()).use_db(cli.surrealdb_database.as_str()).await?;
            commands::serve::serve(
                db,
                &cli.fs_url,
                &cli.user_url,
                web_dir,
                alibaba_studio_api,
                alibaba_studio_base,
                fal_key,
                comfy_key,
                ngrok_ai,
                ngrok_ai_url,
                qwen_asr_0_6b_dir,
                comfy_flux2_klein_i2i_workflow,
                comfy_flux2_dev_i2i_workflow,
                comfy_ltx2_3a2v_workflow,
                sslpub,
                sslpriv,
            )
            .await?;
        }
    }
    Ok(())
}
