//! Setup subcommand orchestration — seeds a running Surfpool instance with
//! program state, locations, operators, customers, and credits.

use anyhow::{Context, Result};
use carwash_helpers::*;
use solana_pubkey::Pubkey;
use solana_rpc_client::rpc_client::RpcClient;
use solana_sdk::signer::keypair::Keypair;
use solana_sdk::signer::Signer;
use std::path::Path;

use crate::config::{self, NetworkConfig, SeedConfig};
use crate::rpc;

/// Directory name for generated keypairs.
const KEYS_DIR: &str = ".keys";

/// Runs the full seed sequence against a running validator.
pub fn run(config_dir: &Path, rpc_url: Option<&str>) -> Result<()> {
    let network = config::load_network_config(config_dir)?;
    let seed = config::load_seed_config(config_dir)?;

    let url = rpc_url.unwrap_or(&network.rpc_url);
    println!("Connecting to {url}");
    let rpc = RpcClient::new(url.to_string());

    // Resolve keys directory relative to config_dir's parent (tools/cli/)
    let keys_dir = config_dir.parent().unwrap_or(config_dir).join(KEYS_DIR);
    std::fs::create_dir_all(&keys_dir)
        .with_context(|| format!("Failed to create {}", keys_dir.display()))?;

    // Step 0: Deploy program via surfnet_setAccount if not already on-chain
    deploy_program_if_needed(url, &network)?;

    let admin = load_or_create_keypair(&keys_dir, "admin")?;
    let treasury = load_or_create_keypair(&keys_dir, "treasury")?;

    // Airdrop to admin
    println!("Airdropping 10 SOL to admin {}", admin.pubkey());
    rpc::airdrop(&rpc, &admin.pubkey(), 10_000_000_000)?;

    // Step 1: InitializeState (skip if already exists)
    initialize_state_if_needed(&rpc, &admin, &treasury, &network)?;

    // Step 2: AddLocation + AddOpsKey for each location
    let locations = seed_locations(&rpc, &admin, &seed, &keys_dir)?;

    // Step 3: CreateCustomer + PurchaseCredits + optional RedeemWash
    seed_customers(&rpc, &seed, &keys_dir, &treasury, &locations)?;

    println!("\nSeed complete!");
    Ok(())
}

/// Deploys the program via `surfnet_setAccount` if not already on-chain.
fn deploy_program_if_needed(rpc_url: &str, network: &NetworkConfig) -> Result<()> {
    let program_id = carwash_program_id();
    let rpc = RpcClient::new(rpc_url.to_string());

    if rpc.get_account(&program_id).is_ok() {
        println!("Program already deployed, skipping");
        return Ok(());
    }

    let so_path = std::path::Path::new(&network.program_so_path);
    if !so_path.exists() {
        anyhow::bail!(
            "Program .so not found at {}. Run `cd program && cargo build-sbf` first.",
            so_path.display()
        );
    }

    println!("Deploying program via surfnet_setAccount...");
    rpc::deploy_program(rpc_url, &program_id, so_path)?;
    println!("  Program ID: {program_id}");
    Ok(())
}

/// Initializes program state if the state PDA doesn't exist yet.
fn initialize_state_if_needed(
    rpc: &RpcClient,
    admin: &Keypair,
    treasury: &Keypair,
    network: &NetworkConfig,
) -> Result<()> {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    if rpc.get_account(&state_pda).is_ok() {
        println!("State PDA already exists, skipping InitializeState");
        return Ok(());
    }

    println!(
        "InitializeState (price={} lamports, window={}s)",
        network.wash_price_lamports, network.claim_window_seconds
    );
    let ix = build_initialize_state_ix(
        &admin.pubkey(),
        &treasury.pubkey(),
        network.wash_price_lamports,
        network.claim_window_seconds,
    );
    rpc::send_instruction(rpc, admin, ix)?;
    println!("  State PDA: {state_pda}");
    Ok(())
}

/// Seeds locations and their operator keypairs. Returns a vec of (location_pda, operator_pda).
fn seed_locations(
    rpc: &RpcClient,
    admin: &Keypair,
    seed: &SeedConfig,
    keys_dir: &Path,
) -> Result<Vec<(Pubkey, Pubkey)>> {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let mut locations = Vec::new();

    for (i, loc) in seed.locations.iter().enumerate() {
        let location_id = i as u64;
        let (location_pda, _) = derive_location_pda(&state_pda, location_id, &program_id);
        let (operator_pda, _) = derive_operator_pda(&location_pda, &program_id);

        // Skip if location already exists
        if rpc.get_account(&location_pda).is_ok() {
            println!("Location {location_id} already exists, skipping");
            locations.push((location_pda, operator_pda));
            continue;
        }

        println!("AddLocation {location_id}: \"{}\"", loc.name);
        let ix = build_add_location_ix(&admin.pubkey(), location_id, location_name(&loc.name));
        rpc::send_instruction(rpc, admin, ix)?;
        println!("  Location PDA: {location_pda}");

        // Add an operator key for this location
        let ops_keypair = load_or_create_keypair(keys_dir, &format!("operator_{i}"))?;
        println!(
            "AddOpsKey for location {location_id}: {}",
            ops_keypair.pubkey()
        );
        let ix = build_add_ops_key_ix(&admin.pubkey(), &operator_pda, &ops_keypair.pubkey());
        rpc::send_instruction(rpc, admin, ix)?;

        locations.push((location_pda, operator_pda));
    }

    Ok(locations)
}

/// Seeds customers with credits and optional pending receipts.
fn seed_customers(
    rpc: &RpcClient,
    seed: &SeedConfig,
    keys_dir: &Path,
    treasury: &Keypair,
    locations: &[(Pubkey, Pubkey)],
) -> Result<()> {
    let program_id = carwash_program_id();

    for (i, cust) in seed.customers.iter().enumerate() {
        let user = load_or_create_keypair(keys_dir, &format!("customer_{i}"))?;

        // Airdrop enough SOL to cover credits + rent
        // credits * wash_price is covered by the purchase, plus some extra for rent
        println!("Airdropping 5 SOL to customer_{i} {}", user.pubkey());
        rpc::airdrop(rpc, &user.pubkey(), 5_000_000_000)?;

        let (customer_pda, _) = derive_customer_pda(&user.pubkey(), &program_id);

        // Skip if customer already exists
        if rpc.get_account(&customer_pda).is_ok() {
            println!("Customer {i} already exists, skipping");
            continue;
        }

        println!("CreateCustomer {i}: {}", user.pubkey());
        let ix = build_create_customer_ix(&user.pubkey());
        rpc::send_instruction(rpc, &user, ix)?;

        println!("PurchaseCredits {i}: {} credits", cust.credits);
        let ix = build_purchase_credits_ix(&user.pubkey(), &treasury.pubkey(), cust.credits);
        rpc::send_instruction(rpc, &user, ix)?;

        if cust.create_receipt {
            if let Some((location_pda, _)) = locations.first() {
                println!("RedeemWash {i}: pending receipt at location 0");
                let ix = build_redeem_wash_ix(&user.pubkey(), location_pda, 0);
                rpc::send_instruction(rpc, &user, ix)?;
            }
        }
    }

    Ok(())
}

/// Loads a keypair from `<dir>/<name>.json`, or creates and saves a new one.
fn load_or_create_keypair(dir: &Path, name: &str) -> Result<Keypair> {
    let path = dir.join(format!("{name}.json"));
    if path.exists() {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let bytes: Vec<u8> = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse keypair {}", path.display()))?;
        // Standard Solana JSON format is 64 bytes; first 32 are the secret key.
        let secret: [u8; 32] = bytes[..32]
            .try_into()
            .context("Keypair file must contain at least 32 bytes")?;
        Ok(Keypair::new_from_array(secret))
    } else {
        let kp = Keypair::new();
        let bytes = kp.to_bytes().to_vec();
        let json = serde_json::to_string(&bytes)?;
        std::fs::write(&path, &json)
            .with_context(|| format!("Failed to write {}", path.display()))?;
        println!("  Created keypair: {}", path.display());
        Ok(kp)
    }
}
