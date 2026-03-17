//! RPC transport helpers for sending instructions to a Solana validator.

use anyhow::{Context, Result};
use serde_json::json;
use solana_instruction::Instruction;
use solana_rpc_client::rpc_client::RpcClient;
use solana_sdk::signer::keypair::Keypair;
use solana_sdk::signer::Signer;
use solana_sdk::transaction::Transaction;

/// BPFLoader2 program ID — used for non-upgradeable program deployment.
const BPF_LOADER_V2: &str = "BPFLoader2111111111111111111111111111111111";

/// Sends a single instruction signed by the payer.
pub fn send_instruction(rpc: &RpcClient, payer: &Keypair, ix: Instruction) -> Result<()> {
    let blockhash = rpc
        .get_latest_blockhash()
        .context("Failed to get latest blockhash")?;
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[payer], blockhash);
    rpc.send_and_confirm_transaction(&tx)
        .context("Transaction failed")?;
    Ok(())
}

/// Requests an airdrop and waits for confirmation.
///
/// Polls up to 30 times (6 seconds) for the transaction to confirm.
/// Falls back to a balance check if polling times out.
pub fn airdrop(rpc: &RpcClient, pubkey: &solana_pubkey::Pubkey, lamports: u64) -> Result<()> {
    let balance_before = rpc.get_balance(pubkey).unwrap_or(0);
    let sig = rpc
        .request_airdrop(pubkey, lamports)
        .context("Airdrop request failed")?;

    for _ in 0..30 {
        if rpc.confirm_transaction(&sig).unwrap_or(false) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    // Fallback: check if the balance increased (Surfpool may not support confirm_transaction)
    let balance_after = rpc.get_balance(pubkey).unwrap_or(0);
    if balance_after > balance_before {
        Ok(())
    } else {
        anyhow::bail!("Airdrop to {pubkey} did not confirm after 6 seconds")
    }
}

/// Deploys a program .so file via Surfpool's `surfnet_setAccount` RPC cheatcode.
///
/// Loads the program as a non-upgradeable BPFLoader2 account, matching the
/// sage-forge pattern for local dev.
pub fn deploy_program(
    rpc_url: &str,
    program_id: &solana_pubkey::Pubkey,
    so_path: &std::path::Path,
) -> Result<()> {
    use std::io::Read;

    let mut file = std::fs::File::open(so_path)
        .with_context(|| format!("Failed to open {}", so_path.display()))?;
    let mut program_bytes = Vec::new();
    file.read_to_end(&mut program_bytes)?;

    let data_hex = hex::encode(&program_bytes);
    let lamports = program_bytes.len() as u64 * 7; // Approximate rent-exempt balance

    let payload = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "surfnet_setAccount",
        "params": [
            program_id.to_string(),
            {
                "lamports": lamports,
                "data": data_hex,
                "owner": BPF_LOADER_V2,
                "executable": true,
                "rentEpoch": 0
            }
        ]
    });

    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(rpc_url)
        .json(&payload)
        .send()
        .context("surfnet_setAccount request failed")?;

    let body: serde_json::Value = resp.json().context("Failed to parse RPC response")?;
    if let Some(err) = body.get("error") {
        anyhow::bail!("surfnet_setAccount error: {err}");
    }

    Ok(())
}
