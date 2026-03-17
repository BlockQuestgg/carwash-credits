//! RON configuration parsing for the CLI seed tool.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

/// Network and program settings.
#[derive(Debug, Deserialize)]
pub struct NetworkConfig {
    /// Solana RPC endpoint URL.
    pub rpc_url: String,
    /// Path to the compiled program .so file (relative to workspace root).
    pub program_so_path: String,
    /// Price per wash credit in lamports.
    pub wash_price_lamports: u64,
    /// Seconds operators have to claim a receipt.
    pub claim_window_seconds: i64,
}

/// Seed data configuration.
#[derive(Debug, Deserialize)]
pub struct SeedConfig {
    /// Locations to create.
    pub locations: Vec<LocationEntry>,
    /// Customers to create with credits.
    pub customers: Vec<CustomerEntry>,
}

/// A location to seed.
#[derive(Debug, Deserialize)]
pub struct LocationEntry {
    /// Human-readable location name (max 32 bytes UTF-8).
    pub name: String,
}

/// A customer to seed.
#[derive(Debug, Deserialize)]
pub struct CustomerEntry {
    /// Number of wash credits to purchase.
    pub credits: u64,
    /// Whether to create a pending receipt for this customer.
    pub create_receipt: bool,
}

/// Loads the network config from a RON file.
pub fn load_network_config(config_dir: &Path) -> Result<NetworkConfig> {
    let path = config_dir.join("network.ron");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    ron::from_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
}

/// Loads the seed config from a RON file.
pub fn load_seed_config(config_dir: &Path) -> Result<SeedConfig> {
    let path = config_dir.join("seed.ron");
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    ron::from_str(&content).with_context(|| format!("Failed to parse {}", path.display()))
}
