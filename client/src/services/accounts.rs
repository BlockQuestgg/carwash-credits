//! Account fetching and deserialization via RPC.
//!
//! Uses `get_account_info` and `get_program_accounts` from the RPC module
//! combined with the SDK's `from_bytes()` methods.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde_json::{json, Value};
use solana_pubkey::Pubkey;

use carwash_helpers::{
    derive_customer_pda, derive_operator_pda, derive_state_pda, derive_vault_pda,
    carwash_program_id,
};
use carwash_sdk::accounts::{
    CustomerAccount, LocationAccount, OperatorAccount, CarWashStateAccount, ReceiptAccount,
    VaultAccount,
};

use crate::services::rpc;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Extract raw bytes from a `getAccountInfo` JSON response.
fn extract_account_data(resp: &Value) -> Result<Vec<u8>, String> {
    let data_arr = resp["result"]["value"]["data"]
        .as_array()
        .ok_or("Account not found")?;
    let b64 = data_arr
        .first()
        .and_then(|v| v.as_str())
        .ok_or("Missing base64 data")?;
    BASE64.decode(b64).map_err(|e| e.to_string())
}

/// Extract `(pubkey_string, raw_bytes)` pairs from a `getProgramAccounts` response.
fn extract_program_accounts(resp: &Value) -> Result<Vec<(String, Vec<u8>)>, String> {
    let arr = resp.as_array().ok_or("Expected array response")?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let pubkey = item["pubkey"].as_str().ok_or("Missing pubkey")?.to_string();
        let data_arr = item["account"]["data"]
            .as_array()
            .ok_or("Missing account data")?;
        let b64 = data_arr
            .first()
            .and_then(|v| v.as_str())
            .ok_or("Missing base64 data")?;
        let bytes = BASE64.decode(b64).map_err(|e| e.to_string())?;
        out.push((pubkey, bytes));
    }
    Ok(out)
}

/// Encode a discriminator as a base58 string for memcmp filters.
fn disc_base58(disc: &[u8; 8]) -> String {
    bs58::encode(disc).into_string()
}

// ---------------------------------------------------------------------------
// Single-account fetchers
// ---------------------------------------------------------------------------

/// Fetch the global CarWashState account.
pub async fn fetch_state() -> Result<CarWashStateAccount, String> {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let resp = rpc::get_account_info(&state_pda.to_string()).await?;
    let data = extract_account_data(&resp)?;
    CarWashStateAccount::from_bytes(&data).map_err(|e| e.to_string())
}

/// Fetch the Customer account for a wallet, if it exists.
pub async fn fetch_customer(wallet: &Pubkey) -> Result<Option<CustomerAccount>, String> {
    let program_id = carwash_program_id();
    let (customer_pda, _) = derive_customer_pda(wallet, &program_id);
    let resp = rpc::get_account_info(&customer_pda.to_string()).await?;
    if resp["result"]["value"].is_null() {
        return Ok(None);
    }
    let data = extract_account_data(&resp)?;
    CustomerAccount::from_bytes(&data)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Fetch the Customer account by its PDA address directly (not the wallet).
///
/// Used when we have the customer PDA (e.g. from a receipt) and need to
/// look up the `authority` wallet field.
pub async fn fetch_customer_by_pda(
    customer_pda: &Pubkey,
) -> Result<Option<CustomerAccount>, String> {
    let resp = rpc::get_account_info(&customer_pda.to_string()).await?;
    if resp["result"]["value"].is_null() {
        return Ok(None);
    }
    let data = extract_account_data(&resp)?;
    CustomerAccount::from_bytes(&data)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Fetch the Vault account for a customer PDA, if it exists.
pub async fn fetch_vault(customer_pda: &Pubkey) -> Result<Option<VaultAccount>, String> {
    let program_id = carwash_program_id();
    let (vault_pda, _) = derive_vault_pda(customer_pda, &program_id);
    let resp = rpc::get_account_info(&vault_pda.to_string()).await?;
    if resp["result"]["value"].is_null() {
        return Ok(None);
    }
    let data = extract_account_data(&resp)?;
    VaultAccount::from_bytes(&data)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Fetch the Operator account for a location PDA, if it exists.
pub async fn fetch_operator(location_pda: &Pubkey) -> Result<Option<OperatorAccount>, String> {
    let program_id = carwash_program_id();
    let (operator_pda, _) = derive_operator_pda(location_pda, &program_id);
    let resp = rpc::get_account_info(&operator_pda.to_string()).await?;
    if resp["result"]["value"].is_null() {
        return Ok(None);
    }
    let data = extract_account_data(&resp)?;
    OperatorAccount::from_bytes(&data)
        .map(Some)
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Multi-account fetchers (getProgramAccounts)
// ---------------------------------------------------------------------------

/// Location discriminator from the SDK.
const LOCATION_DISC: [u8; 8] = [55, 158, 205, 80, 27, 4, 233, 90];

/// Receipt discriminator from the SDK.
const RECEIPT_DISC: [u8; 8] = [131, 50, 128, 142, 215, 129, 124, 30];

/// Fetch all Location accounts.
pub async fn fetch_locations() -> Result<Vec<(Pubkey, LocationAccount)>, String> {
    let program_id = carwash_program_id();
    let filters = vec![json!({
        "memcmp": {
            "offset": 0,
            "bytes": disc_base58(&LOCATION_DISC),
            "encoding": "base58"
        }
    })];

    let resp = rpc::get_program_accounts(&program_id.to_string(), filters).await?;
    let raw = extract_program_accounts(&resp)?;

    let mut locations = Vec::with_capacity(raw.len());
    for (pubkey_str, bytes) in raw {
        let pubkey: Pubkey = pubkey_str.parse().map_err(|e: _| format!("{e}"))?;
        let account = LocationAccount::from_bytes(&bytes).map_err(|e| e.to_string())?;
        locations.push((pubkey, account));
    }
    Ok(locations)
}

/// Fetch all receipts belonging to a specific vault.
pub async fn fetch_receipts_for_vault(
    vault_pda: &Pubkey,
) -> Result<Vec<(Pubkey, ReceiptAccount)>, String> {
    let program_id = carwash_program_id();

    // Filter by receipt discriminator + vault pubkey at offset 40
    // (8 disc + 32 customer = 40)
    let filters = vec![
        json!({
            "memcmp": {
                "offset": 0,
                "bytes": disc_base58(&RECEIPT_DISC),
                "encoding": "base58"
            }
        }),
        json!({
            "memcmp": {
                "offset": 40,
                "bytes": vault_pda.to_string(),
                "encoding": "base58"
            }
        }),
    ];

    let resp = rpc::get_program_accounts(&program_id.to_string(), filters).await?;
    let raw = extract_program_accounts(&resp)?;

    let mut receipts = Vec::with_capacity(raw.len());
    for (pubkey_str, bytes) in raw {
        let pubkey: Pubkey = pubkey_str.parse().map_err(|e: _| format!("{e}"))?;
        let account = ReceiptAccount::from_bytes(&bytes).map_err(|e| e.to_string())?;
        receipts.push((pubkey, account));
    }
    Ok(receipts)
}

/// Fetch pending receipts for a specific location.
///
/// Filters on-chain by receipt discriminator + location pubkey, then
/// client-side filters for `status == 0` (pending).
pub async fn fetch_pending_receipts_for_location(
    location_pda: &Pubkey,
) -> Result<Vec<(Pubkey, ReceiptAccount)>, String> {
    let program_id = carwash_program_id();

    // Filter by receipt discriminator + location pubkey at offset 72
    // (8 disc + 32 customer + 32 vault = 72)
    let filters = vec![
        json!({
            "memcmp": {
                "offset": 0,
                "bytes": disc_base58(&RECEIPT_DISC),
                "encoding": "base58"
            }
        }),
        json!({
            "memcmp": {
                "offset": 72,
                "bytes": location_pda.to_string(),
                "encoding": "base58"
            }
        }),
    ];

    let resp = rpc::get_program_accounts(&program_id.to_string(), filters).await?;
    let raw = extract_program_accounts(&resp)?;

    let mut receipts = Vec::with_capacity(raw.len());
    for (pubkey_str, bytes) in raw {
        let pubkey: Pubkey = pubkey_str.parse().map_err(|e: _| format!("{e}"))?;
        let account = ReceiptAccount::from_bytes(&bytes).map_err(|e| e.to_string())?;
        // Client-side filter: only pending receipts
        if account.status == 0 {
            receipts.push((pubkey, account));
        }
    }
    Ok(receipts)
}
