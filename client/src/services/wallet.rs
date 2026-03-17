//! Wallet bridge via JavaScript interop.
//!
//! Binds to `window.walletBridge` functions exposed by the host page.
//! The JS layer detects installed wallet extensions (Phantom, Backpack,
//! Solflare) and connects via `@solana/wallet-adapter-*` packages.

use wasm_bindgen::prelude::*;

// ---------------------------------------------------------------------------
// Raw JS bindings
// ---------------------------------------------------------------------------

#[wasm_bindgen]
extern "C" {
    /// Return names of wallet extensions detected in the browser.
    #[wasm_bindgen(js_namespace = walletBridge)]
    fn getAvailableWallets() -> JsValue;

    /// Request wallet connection by name. Returns the base58 address.
    #[wasm_bindgen(js_namespace = walletBridge, catch)]
    async fn connect(wallet_name: &str) -> Result<JsValue, JsValue>;

    /// Disconnect the current wallet.
    #[wasm_bindgen(js_namespace = walletBridge, catch)]
    async fn disconnect() -> Result<(), JsValue>;

    /// Get the connected wallet address, or `null` if not connected.
    #[wasm_bindgen(js_namespace = walletBridge)]
    fn getAddress() -> Option<String>;

    /// Check whether a wallet is currently connected.
    #[wasm_bindgen(js_namespace = walletBridge)]
    fn isConnected() -> bool;

    /// Sign and send a transaction built from instruction JSON.
    /// Returns the transaction signature.
    #[wasm_bindgen(js_namespace = walletBridge, catch)]
    async fn signAndSendTransaction(instructions_json: &str) -> Result<JsValue, JsValue>;
}

// ---------------------------------------------------------------------------
// Rust-friendly wrappers
// ---------------------------------------------------------------------------

/// Return names of installed wallet extensions (e.g. `["Phantom", "Solflare"]`).
pub fn available_wallets() -> Vec<String> {
    let js_arr = getAvailableWallets();
    js_sys::Array::from(&js_arr)
        .iter()
        .filter_map(|v| v.as_string())
        .collect()
}

/// Connect to the named wallet. Returns the base58 wallet address.
pub async fn connect_wallet(name: &str) -> Result<String, String> {
    match connect(name).await {
        Ok(js_value) => js_value
            .as_string()
            .ok_or_else(|| "No address returned from wallet bridge".to_string()),
        Err(e) => Err(format!("Wallet connect error: {:?}", e)),
    }
}

/// Disconnect the current wallet.
pub async fn disconnect_wallet() -> Result<(), String> {
    disconnect()
        .await
        .map_err(|e| format!("Wallet disconnect error: {:?}", e))
}

/// Read the currently connected address without side-effects.
pub fn wallet_address() -> Option<String> {
    getAddress()
}

/// Check connection status without side-effects.
pub fn is_wallet_connected() -> bool {
    isConnected()
}

/// Sign and send a transaction containing the given instructions.
///
/// `instructions_json` is a JSON array of instruction objects. The JS
/// bridge constructs a `Transaction`, signs it via the wallet adapter,
/// and sends it to the RPC node.
///
/// Returns the transaction signature string on success.
pub async fn sign_and_send_transaction(instructions_json: &str) -> Result<String, String> {
    match signAndSendTransaction(instructions_json).await {
        Ok(js_value) => js_value
            .as_string()
            .ok_or_else(|| "No signature returned from wallet bridge".to_string()),
        Err(e) => Err(format!("Transaction error: {:?}", e)),
    }
}
