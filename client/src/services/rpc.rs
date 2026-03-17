//! Solana JSON-RPC helpers.
//!
//! All network requests funnel through this module so the RPC endpoint
//! is configured in a single place. For v1 the URL points at a local
//! surfpool instance.

use gloo_net::http::Request;
use serde_json::{json, Value};

/// Default RPC URL targeting a local surfpool node.
const RPC_URL: &str = "http://localhost:8899";

/// Fetch raw account data for `pubkey` from the RPC node.
///
/// Returns the full JSON-RPC response so callers can inspect
/// `result.value.data` (base64-encoded).
pub async fn get_account_info(pubkey: &str) -> Result<Value, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getAccountInfo",
        "params": [pubkey, {"encoding": "base64"}]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    resp.json::<Value>().await.map_err(|e| e.to_string())
}

/// Send a base64-encoded signed transaction to the RPC node.
///
/// Returns the transaction signature on success.
pub async fn send_transaction(tx_base64: &str) -> Result<String, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "sendTransaction",
        "params": [tx_base64, {"encoding": "base64"}]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let result: Value = resp.json().await.map_err(|e| e.to_string())?;

    result["result"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| {
            let err = &result["error"];
            if err.is_object() {
                format!("RPC error: {}", err)
            } else {
                "No transaction signature in response".to_string()
            }
        })
}

/// Fetch the latest blockhash from the RPC node.
///
/// Returns the blockhash string for use in transaction construction.
pub async fn get_latest_blockhash() -> Result<String, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getLatestBlockhash",
        "params": [{"commitment": "confirmed"}]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let result: Value = resp.json().await.map_err(|e| e.to_string())?;

    result["result"]["value"]["blockhash"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No blockhash in response".to_string())
}

/// Fetch program accounts matching the given filters.
///
/// Each filter is a JSON value matching the Solana `getProgramAccounts`
/// filter format (e.g. `{"memcmp": {"offset": 0, "bytes": "..."}}` or
/// `{"dataSize": 123}`).
///
/// Returns the full JSON-RPC response array of `{pubkey, account}` objects.
pub async fn get_program_accounts(program_id: &str, filters: Vec<Value>) -> Result<Value, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getProgramAccounts",
        "params": [program_id, {
            "encoding": "base64",
            "filters": filters
        }]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let result: Value = resp.json().await.map_err(|e| e.to_string())?;

    if let Some(err) = result.get("error") {
        return Err(format!("RPC error: {}", err));
    }

    Ok(result["result"].clone())
}

/// Fetch the SOL balance for `pubkey` in lamports.
pub async fn get_balance(pubkey: &str) -> Result<u64, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getBalance",
        "params": [pubkey]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let result: Value = resp.json().await.map_err(|e| e.to_string())?;

    result["result"]["value"]
        .as_u64()
        .ok_or_else(|| "No balance in response".to_string())
}
