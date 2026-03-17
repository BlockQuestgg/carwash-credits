//! Main customer dashboard — fetches real on-chain data and dispatches transactions.

use leptos::prelude::*;
use solana_pubkey::Pubkey;

use carwash_helpers::{derive_customer_pda, derive_vault_pda, carwash_program_id};
use carwash_sdk::accounts::{LocationAccount, CarWashStateAccount, ReceiptAccount};

use crate::components::connect_wallet::WalletState;
use crate::components::purchase_form::PurchaseForm;
use crate::components::receipt_list::ReceiptList;
use crate::components::redeem_button::RedeemButton;
use crate::components::vault_view::{VaultData, VaultView};
use crate::services::{accounts, transaction};

/// Dashboard displaying vault info, purchase form, location list, and receipts.
///
/// State machine:
/// 1. Loading — fetching state/customer/vault/locations from RPC
/// 2. No profile — show "Create Profile" card
/// 3. Has profile — show VaultView, PurchaseForm, LocationList, ReceiptList
#[component]
pub fn CustomerDashboard() -> impl IntoView {
    let wallet = expect_context::<WalletState>();

    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let state = RwSignal::new(None::<CarWashStateAccount>);
    let vault_data = RwSignal::new(None::<VaultData>);
    let has_profile = RwSignal::new(false);
    let locations = RwSignal::new(Vec::<(Pubkey, LocationAccount)>::new());
    let receipts = RwSignal::new(Vec::<(Pubkey, ReceiptAccount)>::new());
    let next_receipt_id = RwSignal::new(0u64);
    let creating = RwSignal::new(false);
    let tx_result = RwSignal::new(None::<Result<String, String>>);

    let refresh = move || {
        let addr = match wallet.address.get() {
            Some(a) => a,
            None => return,
        };
        loading.set(true);
        error.set(None);

        leptos::task::spawn_local(async move {
            // Fetch state
            match accounts::fetch_state().await {
                Ok(s) => state.set(Some(s)),
                Err(e) => {
                    error.set(Some(format!("Failed to fetch state: {}", e)));
                    loading.set(false);
                    return;
                }
            }

            // Parse wallet pubkey
            let wallet_pk: Pubkey = match addr.parse() {
                Ok(pk) => pk,
                Err(e) => {
                    error.set(Some(format!("Invalid wallet address: {}", e)));
                    loading.set(false);
                    return;
                }
            };

            let program_id = carwash_program_id();
            let (customer_pda, _) = derive_customer_pda(&wallet_pk, &program_id);
            let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);

            // Fetch customer + vault
            match accounts::fetch_customer(&wallet_pk).await {
                Ok(Some(customer)) => {
                    has_profile.set(true);
                    match accounts::fetch_vault(&customer_pda).await {
                        Ok(Some(v)) => {
                            next_receipt_id.set(v.next_receipt_id);
                            vault_data.set(Some(VaultData {
                                balance: v.balance,
                                escrowed: v.escrowed,
                                total_purchased: customer.total_purchased,
                                total_redeemed: customer.total_redeemed,
                            }));
                        }
                        Ok(None) => vault_data.set(Some(VaultData::default())),
                        Err(e) => error.set(Some(format!("Failed to fetch vault: {}", e))),
                    }
                    match accounts::fetch_receipts_for_vault(&vault_pda).await {
                        Ok(r) => receipts.set(r),
                        Err(e) => log::warn!("Failed to fetch receipts: {}", e),
                    }
                }
                Ok(None) => {
                    has_profile.set(false);
                    vault_data.set(None);
                    receipts.set(vec![]);
                }
                Err(e) => error.set(Some(format!("Failed to fetch customer: {}", e))),
            }

            // Fetch locations
            match accounts::fetch_locations().await {
                Ok(locs) => locations.set(locs),
                Err(e) => log::warn!("Failed to fetch locations: {}", e),
            }

            loading.set(false);
        });
    };

    // Initial fetch when wallet connects
    Effect::new(move |_| {
        if wallet.connected.get() {
            refresh();
        }
    });

    let on_create_profile = move |_| {
        let addr = match wallet.address.get() {
            Some(a) => a,
            None => return,
        };
        creating.set(true);
        tx_result.set(None);

        leptos::task::spawn_local(async move {
            let wallet_pk: Pubkey = match addr.parse() {
                Ok(pk) => pk,
                Err(e) => {
                    tx_result.set(Some(Err(format!("Invalid address: {}", e))));
                    creating.set(false);
                    return;
                }
            };
            match transaction::create_customer(&wallet_pk).await {
                Ok(sig) => {
                    tx_result.set(Some(Ok(sig)));
                    has_profile.set(true);
                    vault_data.set(Some(VaultData::default()));
                }
                Err(e) => tx_result.set(Some(Err(e))),
            }
            creating.set(false);
        });
    };

    let on_purchase = {
        let refresh = refresh.clone();
        Callback::new(move |qty: u64| {
            let addr = match wallet.address.get() {
                Some(a) => a,
                None => return,
            };
            let st = match state.get() {
                Some(s) => s,
                None => return,
            };
            tx_result.set(None);

            let refresh = refresh.clone();
            leptos::task::spawn_local(async move {
                let wallet_pk: Pubkey = match addr.parse() {
                    Ok(pk) => pk,
                    Err(e) => {
                        tx_result.set(Some(Err(format!("Invalid address: {}", e))));
                        return;
                    }
                };
                match transaction::purchase_credits(&wallet_pk, &st.treasury, qty).await {
                    Ok(sig) => {
                        tx_result.set(Some(Ok(sig)));
                        refresh();
                    }
                    Err(e) => tx_result.set(Some(Err(e))),
                }
            });
        })
    };

    let on_redeem = {
        let refresh = refresh.clone();
        Callback::new(move |location_pk: Pubkey| {
            let addr = match wallet.address.get() {
                Some(a) => a,
                None => return,
            };
            let rid = next_receipt_id.get();
            tx_result.set(None);

            let refresh = refresh.clone();
            leptos::task::spawn_local(async move {
                let wallet_pk: Pubkey = match addr.parse() {
                    Ok(pk) => pk,
                    Err(e) => {
                        tx_result.set(Some(Err(format!("Invalid address: {}", e))));
                        return;
                    }
                };
                match transaction::redeem_wash(&wallet_pk, &location_pk, rid).await {
                    Ok(sig) => {
                        tx_result.set(Some(Ok(sig)));
                        refresh();
                    }
                    Err(e) => tx_result.set(Some(Err(e))),
                }
            });
        })
    };

    let has_credits =
        Signal::derive(move || vault_data.get().map(|v| v.balance > 0).unwrap_or(false));

    let vault_read = Signal::derive(move || vault_data.get());

    view! {
        <div class="flex flex-col gap-6">
            <div class="flex justify-between items-center">
                <h2 class="text-cw-blue text-xl font-semibold">"Customer Dashboard"</h2>
                <button
                    class="text-sm text-cw-blue underline cursor-pointer hover:opacity-70"
                    on:click=move |_| refresh()
                >
                    "Refresh"
                </button>
            </div>

            // Transaction feedback
            {move || tx_result.get().map(|r| match r {
                Ok(sig) => {
                    let short = if sig.len() > 12 {
                        format!("{}...", &sig[..12])
                    } else {
                        sig.clone()
                    };
                    view! {
                        <div class="bg-green-50 text-green-700 px-4 py-2 rounded-md text-sm">
                            "Tx: " {short}
                        </div>
                    }.into_any()
                }
                Err(e) => view! {
                    <div class="bg-red-50 text-red-700 px-4 py-2 rounded-md text-sm">
                        {e}
                    </div>
                }.into_any(),
            })}

            // Error state
            {move || error.get().map(|e| view! {
                <div class="bg-red-50 text-red-700 px-4 py-3 rounded-md">{e}</div>
            })}

            <Show when=move || loading.get()>
                <div class="text-center py-8 text-gray-400">"Loading..."</div>
            </Show>

            <Show when=move || !loading.get() && !has_profile.get()>
                <div class="bg-white rounded-xl p-8 shadow-sm text-center">
                    <h3 class="text-cw-blue text-lg font-bold mb-2">"Create Your Profile"</h3>
                    <p class="text-gray-500 mb-6 text-sm">
                        "You don't have a customer profile yet. Create one to start purchasing wash credits."
                    </p>
                    <button
                        class="bg-cw-blue text-white px-6 py-2 rounded-md font-semibold cursor-pointer transition-opacity hover:opacity-85 disabled:opacity-50 disabled:cursor-not-allowed"
                        on:click=on_create_profile
                        disabled=move || creating.get()
                    >
                        {move || if creating.get() { "Creating..." } else { "Create Profile" }}
                    </button>
                </div>
            </Show>

            <Show when=move || !loading.get() && has_profile.get()>
                <VaultView vault=vault_read />

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-6">
                    <PurchaseForm on_purchase=on_purchase state=state />

                    <div class="bg-white rounded-xl p-6 shadow-sm">
                        <h3 class="text-cw-blue font-semibold mb-4">"Wash Locations"</h3>
                        {move || {
                            let locs = locations.get();
                            if locs.is_empty() {
                                view! {
                                    <p class="text-gray-400 text-sm italic">"No locations found."</p>
                                }.into_any()
                            } else {
                                locs.into_iter().map(|(pk, loc)| {
                                    view! {
                                        <RedeemButton
                                            location_pubkey=pk
                                            location=loc
                                            has_credits=has_credits
                                            on_redeem=on_redeem
                                        />
                                    }
                                }).collect_view().into_any()
                            }
                        }}
                    </div>
                </div>

                <ReceiptList
                    receipts=receipts
                    locations=locations
                    wallet_address=wallet.address
                />
            </Show>
        </div>
    }
}
