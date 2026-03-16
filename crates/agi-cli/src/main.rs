use clap::Parser;

mod commands;

#[derive(Parser)]
#[command(
    name = "agi",
    about = "Agent Infra — dependency-aware package manager for AI agent infrastructure",
    long_about = "Agent Infra (agi) is a dependency-aware package manager for agent infrastructure — skills, hooks, MCP server configs, and agent definitions.\n\nhttps://agentinfra.sh",
    version,
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: commands::Commands,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    if let Err(e) = commands::execute(cli.command).await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
