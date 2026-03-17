//! Transaction building — serializes instructions to JSON for the wallet bridge.
//!
//! Each function builds an instruction via `carwash-helpers`, serializes
//! it to a JSON format the JS bridge understands, then delegates signing and
//! sending to `wallet::sign_and_send_transaction`.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::Serialize;
use solana_pubkey::Pubkey;

use crate::services::wallet;

/// A single account meta in the JSON instruction payload.
#[derive(Serialize)]
struct AccountMetaJson {
    pubkey: String,
    #[serde(rename = "isSigner")]
    is_signer: bool,
    #[serde(rename = "isWritable")]
    is_writable: bool,
}

/// A single instruction in the JSON payload sent to the JS bridge.
#[derive(Serialize)]
struct InstructionJson {
    #[serde(rename = "programId")]
    program_id: String,
    accounts: Vec<AccountMetaJson>,
    data: String,
}

/// Serialize a `solana_instruction::Instruction` to the JSON format
/// expected by the wallet bridge.
fn instruction_to_json(ix: &solana_instruction::Instruction) -> InstructionJson {
    InstructionJson {
        program_id: ix.program_id.to_string(),
        accounts: ix
            .accounts
            .iter()
            .map(|a| AccountMetaJson {
                pubkey: a.pubkey.to_string(),
                is_signer: a.is_signer,
                is_writable: a.is_writable,
            })
            .collect(),
        data: BASE64.encode(&ix.data),
    }
}

/// Send one or more instructions through the wallet bridge.
///
/// Returns the transaction signature on success.
async fn send_instructions(ixs: Vec<solana_instruction::Instruction>) -> Result<String, String> {
    let json_ixs: Vec<InstructionJson> = ixs.iter().map(instruction_to_json).collect();
    let json = serde_json::to_string(&json_ixs).map_err(|e| e.to_string())?;
    wallet::sign_and_send_transaction(&json).await
}

// ---------------------------------------------------------------------------
// Customer instructions
// ---------------------------------------------------------------------------

/// Create a customer profile and vault for the connected wallet.
pub async fn create_customer(authority: &Pubkey) -> Result<String, String> {
    let ix = carwash_helpers::build_create_customer_ix(authority);
    send_instructions(vec![ix]).await
}

/// Purchase wash credits. Transfers SOL to the treasury.
pub async fn purchase_credits(
    authority: &Pubkey,
    treasury: &Pubkey,
    quantity: u64,
) -> Result<String, String> {
    let ix = carwash_helpers::build_purchase_credits_ix(authority, treasury, quantity);
    send_instructions(vec![ix]).await
}

/// Redeem a wash at a location, creating a pending receipt.
pub async fn redeem_wash(
    authority: &Pubkey,
    location: &Pubkey,
    receipt_id: u64,
) -> Result<String, String> {
    let ix = carwash_helpers::build_redeem_wash_ix(authority, location, receipt_id);
    send_instructions(vec![ix]).await
}

// ---------------------------------------------------------------------------
// Operator instructions
// ---------------------------------------------------------------------------

/// Claim a pending receipt as an operator.
pub async fn claim_wash(
    signer: &Pubkey,
    operator_pda: &Pubkey,
    location: &Pubkey,
    customer: &Pubkey,
    vault: &Pubkey,
    receipt: &Pubkey,
    key_index: u8,
) -> Result<String, String> {
    let ix = carwash_helpers::build_claim_wash_ix(
        signer,
        operator_pda,
        location,
        customer,
        vault,
        receipt,
        key_index,
    );
    send_instructions(vec![ix]).await
}

// ---------------------------------------------------------------------------
// Permissionless
// ---------------------------------------------------------------------------

/// Expire an overdue receipt, returning escrowed credits to the customer.
pub async fn crank_expire_wash(
    cranker: &Pubkey,
    customer_authority: &Pubkey,
    vault: &Pubkey,
    receipt: &Pubkey,
) -> Result<String, String> {
    let ix =
        carwash_helpers::build_crank_expire_wash_ix(cranker, customer_authority, vault, receipt);
    send_instructions(vec![ix]).await
}
