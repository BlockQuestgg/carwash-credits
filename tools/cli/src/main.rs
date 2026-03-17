//! Car Wash CLI — seed tool for populating a local Surfpool instance
//! with program data for client development.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod config;
mod rpc;
mod seed;

/// Car Wash Credits CLI tool.
#[derive(Parser)]
#[command(
    name = "carwash-cli",
    about = "Seed and manage CarWash program data"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// Available subcommands.
#[derive(Subcommand)]
enum Commands {
    /// Run the full seed sequence: state, locations, operators, customers, credits.
    Setup {
        /// Path to config directory containing network.ron and seed.ron.
        #[arg(long, default_value = "tools/cli/config")]
        config_dir: PathBuf,

        /// Override the RPC URL from network.ron.
        #[arg(long)]
        rpc_url: Option<String>,
    },
    /// Request an airdrop to a wallet on the local validator.
    Airdrop {
        /// Base58-encoded public key to airdrop to.
        pubkey: String,

        /// Amount of SOL to airdrop.
        #[arg(long, default_value = "10")]
        sol: f64,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Setup {
            config_dir,
            rpc_url,
        } => {
            seed::run(&config_dir, rpc_url.as_deref())?;
        }
        Commands::Airdrop { pubkey, sol } => {
            let pubkey: solana_pubkey::Pubkey = pubkey
                .parse()
                .map_err(|e| anyhow::anyhow!("Invalid pubkey '{}': {}", pubkey, e))?;
            let lamports = (sol * 1_000_000_000.0) as u64;
            let rpc =
                solana_rpc_client::rpc_client::RpcClient::new("http://localhost:8899".to_string());
            println!("Airdropping {sol} SOL ({lamports} lamports) to {pubkey}");
            rpc::airdrop(&rpc, &pubkey, lamports)?;
            println!("Done!");
        }
    }

    Ok(())
}
