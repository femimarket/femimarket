use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Simulate { input: std::path::PathBuf },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Command::Simulate { input } => {
            print!(
                "{}",
                zinc_service::commands::simulate::command::simulate(&input)?
            );
            Ok(())
        }
    }
}
