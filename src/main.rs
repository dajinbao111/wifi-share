use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wifi-share", version, about = "Windows WiFi hotspot sharing tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all network adapters and their status
    List,
    /// Start WiFi hotspot sharing
    Start {
        /// Network adapter to share internet from (name or index)
        #[arg(long)]
        share_adapter: Option<String>,
        /// Wireless adapter to emit hotspot (name or index)
        #[arg(long)]
        hotspot_adapter: Option<String>,
        /// WiFi SSID (auto-generated if omitted)
        #[arg(long)]
        ssid: Option<String>,
        /// WiFi password, at least 8 characters (auto-generated if omitted)
        #[arg(long)]
        password: Option<String>,
    },
    /// Stop WiFi hotspot sharing
    Stop,
    /// Show current sharing status
    Status,
    /// View or set default configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show current configuration
    Show,
    /// Set default configuration values
    Set {
        #[arg(long)]
        ssid: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::List => {
            println!("List adapters - not yet implemented");
        }
        Commands::Start { .. } => {
            println!("Start hotspot - not yet implemented");
        }
        Commands::Stop => {
            println!("Stop hotspot - not yet implemented");
        }
        Commands::Status => {
            println!("Status - not yet implemented");
        }
        Commands::Config { action } => match action {
            ConfigAction::Show => {
                println!("Config show - not yet implemented");
            }
            ConfigAction::Set { .. } => {
                println!("Config set - not yet implemented");
            }
        },
    }

    Ok(())
}
