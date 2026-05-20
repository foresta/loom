use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "loom", version, about = "AI-era harness for individual developers")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize Loom for this repository
    Init {
        /// Initialize in personal scope (~/.config/loom/)
        #[arg(long)]
        personal: bool,
    },
}

pub async fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Init { personal } => crate::commands::init::run(personal).await,
    }
}
