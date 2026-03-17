//! Pending receipt card for the operator dashboard — shows receipt details + claim/expire buttons.

use leptos::prelude::*;
use carwash_sdk::accounts::ReceiptAccount;
use solana_pubkey::Pubkey;

use crate::components::time_display::{format_timestamp, Countdown};
use crate::services::{accounts, transaction};

/// Get the current unix timestamp in seconds from the browser clock.
fn now_secs() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

/// A single pending receipt card with "Claim" and/or "Expire" buttons for operators.
///
/// Shows a live countdown to expiry. Once expired, shows an "Expire Receipt"
/// button that calls `CrankExpireWash` to return credits to the customer.
#[component]
pub fn PendingReceiptCard(
    /// The on-chain receipt PDA address.
    receipt_pubkey: Pubkey,
    /// The deserialized receipt account.
    receipt: ReceiptAccount,
    /// The operator PDA for the selected location.
    operator_pda: Pubkey,
    /// The location PDA.
    location_pda: Pubkey,
    /// The operator's position in `ops_keys`.
    key_index: u8,
    /// Callback invoked after a successful claim or expire to trigger refresh.
    on_claimed: Callback<()>,
) -> impl IntoView {
    let claiming = RwSignal::new(false);
    let expiring = RwSignal::new(false);
    let action_error = RwSignal::new(None::<String>);

    let customer_pda = receipt.customer;
    let vault = receipt.vault;
    let expires_at = receipt.expires_at;
    let is_expired = expires_at < now_secs();

    let on_claim = move |_| {
        claiming.set(true);
        action_error.set(None);

        let receipt_pk = receipt_pubkey;
        let op_pda = operator_pda;
        let loc_pda = location_pda;
        let ki = key_index;
        let cust = customer_pda;
        let v = vault;

        leptos::task::spawn_local(async move {
            let signer_addr = crate::services::wallet::wallet_address();
            let signer: Pubkey = match signer_addr.and_then(|a| a.parse().ok()) {
                Some(pk) => pk,
                None => {
                    action_error.set(Some("Wallet not connected".into()));
                    claiming.set(false);
                    return;
                }
            };
            match transaction::claim_wash(&signer, &op_pda, &loc_pda, &cust, &v, &receipt_pk, ki)
                .await
            {
                Ok(_sig) => on_claimed.run(()),
                Err(e) => action_error.set(Some(friendly_error(e))),
            }
            claiming.set(false);
        });
    };

    let on_expire = move |_| {
        expiring.set(true);
        action_error.set(None);

        let receipt_pk = receipt_pubkey;
        let cust_pda = customer_pda;
        let v = vault;

        leptos::task::spawn_local(async move {
            let cranker_addr = crate::services::wallet::wallet_address();
            let cranker: Pubkey = match cranker_addr.and_then(|a| a.parse().ok()) {
                Some(pk) => pk,
                None => {
                    action_error.set(Some("Wallet not connected".into()));
                    expiring.set(false);
                    return;
                }
            };

            // Fetch customer account to get the authority wallet for rent refund
            let customer_authority = match accounts::fetch_customer_by_pda(&cust_pda).await {
                Ok(Some(cust)) => cust.authority,
                Ok(None) => {
                    action_error.set(Some("Customer account not found".into()));
                    expiring.set(false);
                    return;
                }
                Err(e) => {
                    action_error.set(Some(format!("Failed to fetch customer: {}", e)));
                    expiring.set(false);
                    return;
                }
            };

            match transaction::crank_expire_wash(&cranker, &customer_authority, &v, &receipt_pk)
                .await
            {
                Ok(_sig) => on_claimed.run(()),
                Err(e) => action_error.set(Some(friendly_error(e))),
            }
            expiring.set(false);
        });
    };

    view! {
        <div class="border border-gray-100 rounded-lg p-4 mb-2">
            <div class="flex justify-between items-center mb-2">
                <span class="text-sm font-semibold text-cw-dark">
                    "Receipt #" {receipt.receipt_id.to_string()}
                </span>
                <span class="text-xs font-semibold px-2 py-0.5 rounded bg-yellow-100 text-yellow-700">
                    "Pending"
                </span>
            </div>
            <div class="text-xs text-gray-400 space-y-0.5 mb-3">
                <div>"Credits: " {receipt.credits_amount.to_string()}</div>
                <div>"Created: " {format_timestamp(receipt.created_at)}</div>
                <div class="flex items-center gap-1">
                    "Claim window: "
                    <Countdown expires_at=expires_at />
                </div>
            </div>

            {move || action_error.get().map(|e| view! {
                <div class="text-xs text-red-600 mb-2">{e}</div>
            })}

            <div class="flex gap-2">
                {if !is_expired {
                    Some(view! {
                        <button
                            class="flex-1 bg-green-600 text-white py-1.5 rounded-md text-sm font-semibold cursor-pointer transition-opacity hover:opacity-85 disabled:opacity-50 disabled:cursor-not-allowed"
                            on:click=on_claim
                            disabled=move || claiming.get() || expiring.get()
                        >
                            {move || if claiming.get() { "Claiming..." } else { "Claim Wash" }}
                        </button>
                    })
                } else {
                    None
                }}
                {if is_expired {
                    Some(view! {
                        <button
                            class="flex-1 bg-orange-500 text-white py-1.5 rounded-md text-sm font-semibold cursor-pointer transition-opacity hover:opacity-85 disabled:opacity-50 disabled:cursor-not-allowed"
                            on:click=on_expire
                            disabled=move || expiring.get() || claiming.get()
                        >
                            {move || if expiring.get() { "Expiring..." } else { "Expire Receipt" }}
                        </button>
                    })
                } else {
                    None
                }}
            </div>
        </div>
    }
}

/// Clean up verbose JS error messages into something user-friendly.
fn friendly_error(e: String) -> String {
    if e.contains("no record of a prior credit") {
        "Wallet has insufficient SOL to pay transaction fees. Fund your wallet and try again."
            .to_string()
    } else if e.contains("ReceiptNotExpired") {
        "Receipt has not expired yet — claim window is still open.".to_string()
    } else if e.contains("ReceiptNotPending") {
        "Receipt is no longer pending (already claimed or expired).".to_string()
    } else if e.contains("Unauthorized") || e.contains("OperatorKeyMismatch") {
        "Your wallet is not authorized to claim this receipt.".to_string()
    } else {
        e
    }
}
