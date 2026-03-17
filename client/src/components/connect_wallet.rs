//! Wallet connect / disconnect button component with multi-wallet picker.

use leptos::prelude::*;

use crate::services::{rpc, wallet};

/// Reactive wallet connection state shared across the application.
#[derive(Clone, Copy)]
pub struct WalletState {
    /// Whether a wallet is currently connected.
    pub connected: RwSignal<bool>,
    /// Base58 address of the connected wallet, if any.
    pub address: RwSignal<Option<String>>,
    /// Whether a connection attempt is in progress.
    pub connecting: RwSignal<bool>,
    /// Last error message from a wallet operation.
    pub error: RwSignal<Option<String>>,
    /// Whether the wallet picker dropdown is visible.
    pub picking: RwSignal<bool>,
    /// Names of detected wallet extensions.
    pub wallets: RwSignal<Vec<String>>,
    /// SOL balance in lamports (fetched after connect).
    pub balance_lamports: RwSignal<Option<u64>>,
}

impl WalletState {
    /// Create a new disconnected wallet state.
    pub fn new() -> Self {
        Self {
            connected: RwSignal::new(false),
            address: RwSignal::new(None),
            connecting: RwSignal::new(false),
            error: RwSignal::new(None),
            picking: RwSignal::new(false),
            wallets: RwSignal::new(Vec::new()),
            balance_lamports: RwSignal::new(None),
        }
    }

    /// Detect available wallets and either connect directly (if only one)
    /// or open the picker dropdown.
    pub fn start_connect(&self) {
        let detected = wallet::available_wallets();
        if detected.is_empty() {
            self.error.set(Some(
                "No Solana wallet found. Install Phantom, Backpack, or Solflare.".into(),
            ));
            return;
        }
        if detected.len() == 1 {
            self.connect_to(&detected[0]);
            return;
        }
        self.wallets.set(detected);
        self.picking.set(true);
    }

    /// Connect to a specific wallet by name.
    pub fn connect_to(&self, name: &str) {
        let name = name.to_string();
        self.picking.set(false);
        self.connecting.set(true);
        self.error.set(None);

        let connected = self.connected;
        let address = self.address;
        let connecting = self.connecting;
        let error = self.error;
        let balance = self.balance_lamports;

        leptos::task::spawn_local(async move {
            match wallet::connect_wallet(&name).await {
                Ok(addr) => {
                    // Fetch SOL balance
                    if let Ok(bal) = rpc::get_balance(&addr).await {
                        balance.set(Some(bal));
                    }
                    connected.set(true);
                    address.set(Some(addr));
                }
                Err(e) => {
                    error.set(Some(e));
                }
            }
            connecting.set(false);
        });
    }

    /// Disconnect the current wallet.
    pub fn disconnect(&self) {
        let connected = self.connected;
        let address = self.address;
        let error = self.error;
        let balance = self.balance_lamports;

        leptos::task::spawn_local(async move {
            match wallet::disconnect_wallet().await {
                Ok(()) => {
                    connected.set(false);
                    address.set(None);
                    balance.set(None);
                }
                Err(e) => {
                    error.set(Some(e));
                }
            }
        });
    }

    /// Return a shortened display address (e.g. `"Demo...a3f9"`).
    pub fn short_address(&self) -> Option<String> {
        self.address.get().map(|a| {
            if a.len() > 8 {
                format!("{}...{}", &a[..4], &a[a.len() - 4..])
            } else {
                a
            }
        })
    }
}

impl Default for WalletState {
    fn default() -> Self {
        Self::new()
    }
}

/// Button that toggles wallet connection.
///
/// When clicked while disconnected, detects available wallets. If multiple
/// are found a dropdown picker appears; if only one, connects directly.
/// Displays the shortened address when connected.
#[component]
pub fn ConnectWallet() -> impl IntoView {
    let wallet = expect_context::<WalletState>();

    let on_click = move |_| {
        if wallet.connected.get() {
            wallet.disconnect();
        } else if wallet.picking.get() {
            wallet.picking.set(false);
        } else {
            wallet.start_connect();
        }
    };

    view! {
        <div class="relative flex items-center gap-2">
            {move || wallet.balance_lamports.get().map(|bal| {
                let sol = bal as f64 / 1_000_000_000.0;
                view! {
                    <span class="text-cw-yellow/70 text-xs font-mono">
                        {format!("{:.2} SOL", sol)}
                    </span>
                }
            })}
            <button
                class="bg-cw-yellow text-cw-blue px-5 py-2 rounded-md font-semibold text-sm cursor-pointer transition-opacity hover:opacity-85 disabled:opacity-50 disabled:cursor-not-allowed"
                on:click=on_click
                disabled=move || wallet.connecting.get()
            >
                {move || {
                    if wallet.connecting.get() {
                        "Connecting...".to_string()
                    } else if let Some(addr) = wallet.short_address() {
                        addr
                    } else {
                        "Connect Wallet".to_string()
                    }
                }}
            </button>
            <Show when=move || wallet.picking.get()>
                <div class="absolute top-full right-0 mt-1 bg-white rounded-lg shadow-lg border border-gray-200 py-1 z-50 min-w-48">
                    {move || {
                        wallet.wallets.get().into_iter().map(|name| {
                            let name_click = name.clone();
                            view! {
                                <button
                                    class="w-full text-left px-4 py-2 text-sm text-cw-dark hover:bg-gray-100 cursor-pointer"
                                    on:click=move |_| wallet.connect_to(&name_click)
                                >
                                    {name}
                                </button>
                            }
                        }).collect_view()
                    }}
                </div>
            </Show>
            {move || wallet.error.get().map(|e| view! {
                <span class="text-red-500 text-xs">{e}</span>
            })}
        </div>
    }
}
