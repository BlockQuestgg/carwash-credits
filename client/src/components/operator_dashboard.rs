//! Operator dashboard — location selection, pending receipts, claim flow.

use leptos::prelude::*;
use solana_pubkey::Pubkey;

use carwash_helpers::{derive_operator_pda, carwash_program_id};
use carwash_sdk::accounts::{LocationAccount, ReceiptAccount};

use crate::components::connect_wallet::WalletState;
use crate::components::pending_receipt_card::PendingReceiptCard;
use crate::components::redeem_button::location_name_str;
use crate::services::accounts;

/// Operator dashboard for selecting a location and claiming pending receipts.
///
/// Flow:
/// 1. Fetch all locations on mount
/// 2. Show location cards (active only) — click to select
/// 3. On select: fetch Operator, check if wallet is in ops_keys
/// 4. Fetch pending receipts for selected location
/// 5. Show receipt cards with "Claim" buttons
#[component]
pub fn OperatorDashboard() -> impl IntoView {
    let wallet = expect_context::<WalletState>();

    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let locations = RwSignal::new(Vec::<(Pubkey, LocationAccount)>::new());

    // Selected location state
    let selected_location = RwSignal::new(None::<Pubkey>);
    let key_index = RwSignal::new(None::<u8>);
    let operator_pda = RwSignal::new(None::<Pubkey>);
    let auth_error = RwSignal::new(None::<String>);
    let pending_receipts = RwSignal::new(Vec::<(Pubkey, ReceiptAccount)>::new());
    let receipts_loading = RwSignal::new(false);

    // Fetch locations on mount
    let fetch_locations = move || {
        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match accounts::fetch_locations().await {
                Ok(locs) => locations.set(locs),
                Err(e) => error.set(Some(format!("Failed to fetch locations: {}", e))),
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        if wallet.connected.get() {
            fetch_locations();
        }
    });

    // When a location is selected, check operator authorization
    let select_location = move |loc_pk: Pubkey| {
        selected_location.set(Some(loc_pk));
        auth_error.set(None);
        key_index.set(None);
        operator_pda.set(None);
        pending_receipts.set(vec![]);
        receipts_loading.set(true);

        let wallet_addr = wallet.address.get();

        leptos::task::spawn_local(async move {
            let wallet_pk: Pubkey = match wallet_addr.and_then(|a| a.parse().ok()) {
                Some(pk) => pk,
                None => {
                    auth_error.set(Some("Wallet not connected".into()));
                    receipts_loading.set(false);
                    return;
                }
            };

            let program_id = carwash_program_id();
            let (op_pda, _) = derive_operator_pda(&loc_pk, &program_id);
            operator_pda.set(Some(op_pda));

            // Fetch operator account
            match accounts::fetch_operator(&loc_pk).await {
                Ok(Some(op)) => {
                    // Check if wallet is in ops_keys
                    match op.ops_keys.iter().position(|k| *k == wallet_pk) {
                        Some(idx) => {
                            key_index.set(Some(idx as u8));
                        }
                        None => {
                            auth_error.set(Some(
                                "Your wallet is not an authorized operator for this location."
                                    .into(),
                            ));
                            receipts_loading.set(false);
                            return;
                        }
                    }
                }
                Ok(None) => {
                    auth_error.set(Some("No operator account found for this location.".into()));
                    receipts_loading.set(false);
                    return;
                }
                Err(e) => {
                    auth_error.set(Some(format!("Failed to fetch operator: {}", e)));
                    receipts_loading.set(false);
                    return;
                }
            }

            // Fetch pending receipts
            match accounts::fetch_pending_receipts_for_location(&loc_pk).await {
                Ok(r) => pending_receipts.set(r),
                Err(e) => {
                    auth_error.set(Some(format!("Failed to fetch receipts: {}", e)));
                }
            }
            receipts_loading.set(false);
        });
    };

    let refresh_receipts = move || {
        if let Some(loc_pk) = selected_location.get() {
            receipts_loading.set(true);
            leptos::task::spawn_local(async move {
                match accounts::fetch_pending_receipts_for_location(&loc_pk).await {
                    Ok(r) => pending_receipts.set(r),
                    Err(e) => log::warn!("Failed to refresh receipts: {}", e),
                }
                receipts_loading.set(false);
            });
        }
    };

    let on_claimed = Callback::new(move |_: ()| {
        refresh_receipts();
    });

    view! {
        <div class="flex flex-col gap-6">
            <div class="flex justify-between items-center">
                <h2 class="text-cw-blue text-xl font-semibold">"Operator Dashboard"</h2>
                <button
                    class="text-sm text-cw-blue underline cursor-pointer hover:opacity-70"
                    on:click=move |_| {
                        fetch_locations();
                        if selected_location.get().is_some() {
                            refresh_receipts();
                        }
                    }
                >
                    "Refresh"
                </button>
            </div>

            // Low balance warning
            {move || {
                let bal = wallet.balance_lamports.get();
                match bal {
                    Some(b) if b < 5_000_000 => Some(view! {
                        <div class="bg-yellow-50 text-yellow-700 px-4 py-3 rounded-md text-sm">
                            "Your wallet has very low SOL ("
                            {format!("{:.4}", b as f64 / 1_000_000_000.0)}
                            " SOL). You need SOL to pay transaction fees for claiming washes."
                        </div>
                    }),
                    _ => None,
                }
            }}

            // Error
            {move || error.get().map(|e| view! {
                <div class="bg-red-50 text-red-700 px-4 py-3 rounded-md">{e}</div>
            })}

            <Show when=move || loading.get()>
                <div class="text-center py-8 text-gray-400">"Loading locations..."</div>
            </Show>

            // Location selection
            <Show when=move || !loading.get()>
                <div class="bg-white rounded-xl p-6 shadow-sm">
                    <h3 class="text-cw-blue font-semibold mb-4">"Select a Location"</h3>
                    {move || {
                        let locs = locations.get();
                        let sel = selected_location.get();
                        if locs.is_empty() {
                            return view! {
                                <p class="text-gray-400 text-sm italic">"No locations found."</p>
                            }.into_any();
                        }
                        locs.into_iter()
                            .filter(|(_, loc)| loc.is_active == 1)
                            .map(|(pk, loc)| {
                                let name = location_name_str(&loc.name);
                                let is_selected = sel == Some(pk);
                                let border = if is_selected {
                                    "border-cw-blue bg-blue-50"
                                } else {
                                    "border-gray-200 hover:border-cw-blue"
                                };
                                view! {
                                    <button
                                        class={format!(
                                            "block w-full text-left p-3 mb-2 rounded-lg border-2 {} cursor-pointer transition",
                                            border
                                        )}
                                        on:click=move |_| select_location(pk)
                                    >
                                        <span class="font-semibold text-cw-dark">{name}</span>
                                        <span class="text-xs text-gray-400 ml-2">
                                            "ID: " {loc.location_id.to_string()}
                                        </span>
                                    </button>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </div>
            </Show>

            // Selected location — auth error or pending receipts
            <Show when=move || selected_location.get().is_some()>
                {move || auth_error.get().map(|e| view! {
                    <div class="bg-red-50 text-red-700 px-4 py-3 rounded-md">{e}</div>
                })}

                <Show when=move || receipts_loading.get()>
                    <div class="text-center py-4 text-gray-400">"Loading receipts..."</div>
                </Show>

                <Show when=move || key_index.get().is_some() && !receipts_loading.get()>
                    <div class="bg-white rounded-xl p-6 shadow-sm">
                        <h3 class="text-cw-blue font-semibold mb-4">"Pending Receipts"</h3>
                        {move || {
                            let recs = pending_receipts.get();
                            let ki = key_index.get().unwrap_or(0);
                            let op_pda = operator_pda.get().unwrap_or_default();
                            let loc_pk = selected_location.get().unwrap_or_default();

                            if recs.is_empty() {
                                return view! {
                                    <p class="text-gray-400 text-sm italic">
                                        "No pending receipts at this location."
                                    </p>
                                }.into_any();
                            }

                            recs.into_iter().map(|(rpk, receipt)| {
                                view! {
                                    <PendingReceiptCard
                                        receipt_pubkey=rpk
                                        receipt=receipt
                                        operator_pda=op_pda
                                        location_pda=loc_pk
                                        key_index=ki
                                        on_claimed=on_claimed
                                    />
                                }
                            }).collect_view().into_any()
                        }}
                    </div>
                </Show>
            </Show>
        </div>
    }
}
