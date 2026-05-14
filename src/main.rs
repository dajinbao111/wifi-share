use clap::{Parser, Subcommand};
use windows::core::BOOL;

mod adapter;
mod error;

use error::WifiShareError;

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

fn require_admin() -> anyhow::Result<()> {
    use windows::Win32::Security::{
        AllocateAndInitializeSid, CheckTokenMembership, FreeSid, PSID, SECURITY_NT_AUTHORITY,
    };

    unsafe {
        let mut sid = PSID(std::ptr::null_mut());

        // SECURITY_BUILTIN_DOMAIN_RID = 0x20, DOMAIN_ALIAS_RID_ADMINS = 0x220
        AllocateAndInitializeSid(
            &SECURITY_NT_AUTHORITY,
            2,
            0x20,
            0x220,
            0,
            0,
            0,
            0,
            0,
            0,
            &mut sid,
        )?;

        let mut is_member = BOOL(0);
        let _ = CheckTokenMembership(None, sid, &mut is_member);
        FreeSid(sid);

        if !is_member.as_bool() {
            return Err(WifiShareError::AdminRequired.into());
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::List => {
            let adapters = adapter::enumerate_adapters()?;
            print_adapter_table(&adapters);
        }
        Commands::Start {
            share_adapter,
            hotspot_adapter,
            ssid,
            password,
        } => {
            require_admin()?;
            println!("Starting hotspot...");
            let _ = (share_adapter, hotspot_adapter, ssid, password);
        }
        Commands::Stop => {
            require_admin()?;
            println!("Stopping hotspot...");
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

fn print_adapter_table(adapters: &[adapter::AdapterInfo]) {
    println!(
        "{:<6} {:<18} {:<12} {:<10} {:<9} {}",
        "Index", "Name", "Type", "Connected", "Internet", "Hotspot"
    );
    println!(
        "{:-<6} {:-<18} {:-<12} {:-<10} {:-<9} {:-<8}",
        "", "", "", "", "", ""
    );
    for a in adapters {
        let hotspot = if a.adapter_type == adapter::AdapterType::WiFi {
            if a.supports_hotspot { "Yes" } else { "No" }
        } else {
            "-"
        };
        println!(
            "{:<6} {:<18} {:<12} {:<10} {:<9} {}",
            a.index,
            a.name,
            a.adapter_type.to_string(),
            if a.connected { "Yes" } else { "No" },
            if a.has_internet { "Yes" } else { "No" },
            hotspot,
        );
    }
}
