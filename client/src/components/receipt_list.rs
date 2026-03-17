//! Receipt list component — shows all receipts for the customer.

use leptos::prelude::*;
use carwash_sdk::accounts::{LocationAccount, ReceiptAccount};
use solana_pubkey::Pubkey;

use crate::components::redeem_button::location_name_str;
use crate::components::time_display::{format_timestamp, Countdown};
use crate::services::transaction;

/// Status badge text and color class for a receipt.
fn status_badge(status: u8) -> (&'static str, &'static str) {
    match status {
        0 => ("Pending", "bg-yellow-100 text-yellow-700"),
        1 => ("Claimed", "bg-green-100 text-green-700"),
        2 => ("Expired", "bg-gray-100 text-gray-500"),
        _ => ("Unknown", "bg-gray-100 text-gray-500"),
    }
}

/// Displays all receipts for the connected customer's vault.
///
/// Color-coded status badges (pending=yellow, claimed=green, expired=gray).
/// Pending receipts show a live countdown to expiry and a "Reclaim Credits"
/// button once expired.
#[component]
pub fn ReceiptList(
    /// All receipts for this customer's vault.
    receipts: RwSignal<Vec<(Pubkey, ReceiptAccount)>>,
    /// All locations (for name lookup).
    locations: RwSignal<Vec<(Pubkey, LocationAccount)>>,
    /// Connected wallet address (for crank_expire_wash customer_authority).
    wallet_address: RwSignal<Option<String>>,
) -> impl IntoView {
    view! {
        <div class="bg-white rounded-xl p-6 shadow-sm">
            <h3 class="text-cw-blue font-semibold mb-4">"Receipts"</h3>
            {move || {
                let recs = receipts.get();
                if recs.is_empty() {
                    return view! {
                        <p class="text-gray-400 text-sm italic">"No receipts yet."</p>
                    }.into_any();
                }

                let locs = locations.get();
                recs.into_iter().map(|(receipt_pk, receipt)| {
                    let (label, badge_class) = status_badge(receipt.status);

                    // Look up location name
                    let loc_name = locs.iter()
                        .find(|(pk, _)| *pk == receipt.location)
                        .map(|(_, loc)| location_name_str(&loc.name))
                        .unwrap_or_else(|| {
                            let s = receipt.location.to_string();
                            format!("{}...", &s[..8.min(s.len())])
                        });

                    let is_pending = receipt.status == 0;
                    let expires_at = receipt.expires_at;

                    let vault_pk = receipt.vault;
                    let receipt_pk_clone = receipt_pk;
                    let wallet_addr = wallet_address.get();

                    let on_expire = move |_| {
                        let addr = match wallet_addr.clone() {
                            Some(a) => a,
                            None => return,
                        };
                        let vault_pk = vault_pk;
                        let receipt_pk = receipt_pk_clone;

                        leptos::task::spawn_local(async move {
                            let cranker: Pubkey = match addr.parse() {
                                Ok(pk) => pk,
                                Err(_) => return,
                            };
                            let _ = transaction::crank_expire_wash(
                                &cranker,
                                &cranker,
                                &vault_pk,
                                &receipt_pk,
                            ).await;
                        });
                    };

                    view! {
                        <div class="border border-gray-100 rounded-lg p-3 mb-2">
                            <div class="flex justify-between items-center mb-1">
                                <span class="text-sm font-semibold text-cw-dark">
                                    "Receipt #" {receipt.receipt_id.to_string()}
                                </span>
                                <span class={format!("text-xs font-semibold px-2 py-0.5 rounded {}", badge_class)}>
                                    {label}
                                </span>
                            </div>
                            <div class="text-xs text-gray-400 space-y-0.5">
                                <div>"Location: " {loc_name}</div>
                                <div>"Credits: " {receipt.credits_amount.to_string()}</div>
                                <div>"Created: " {format_timestamp(receipt.created_at)}</div>
                                {if is_pending {
                                    view! {
                                        <div class="flex items-center gap-1">
                                            "Expires in: "
                                            <Countdown expires_at=expires_at />
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div>"Expires: " {format_timestamp(receipt.expires_at)}</div>
                                    }.into_any()
                                }}
                            </div>
                            {if is_pending {
                                Some(view! {
                                    <button
                                        class="mt-2 text-xs text-orange-600 underline cursor-pointer hover:text-orange-800"
                                        on:click=on_expire
                                    >
                                        "Reclaim Credits (Expire)"
                                    </button>
                                })
                            } else {
                                None
                            }}
                        </div>
                    }
                }).collect_view().into_any()
            }}
        </div>
    }
}
