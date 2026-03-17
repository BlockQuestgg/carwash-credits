//! Root application component.

use leptos::prelude::*;

use crate::components::connect_wallet::WalletState;
use crate::components::role_selection::Role;
use crate::components::{ConnectWallet, CustomerDashboard, OperatorDashboard, RoleSelection};

/// Top-level application shell.
///
/// Renders one of three states:
/// 1. No role selected → `RoleSelection` picker
/// 2. Role selected, wallet not connected → wallet connect prompt
/// 3. Role selected + wallet connected → role-specific dashboard
#[component]
pub fn App() -> impl IntoView {
    let wallet = WalletState::new();
    provide_context(wallet);

    let (role, set_role) = signal(None::<Role>);

    view! {
        <div class="min-h-screen bg-cw-light text-cw-dark">
            <header class="bg-cw-blue text-cw-yellow px-8 py-4 flex justify-between items-center">
                <div class="flex items-center gap-4">
                    <h1 class="text-2xl font-bold">"Car Wash Credits"</h1>
                    {move || role.get().map(|r| {
                        let label = match r {
                            Role::Customer => "Customer",
                            Role::Operator => "Operator",
                        };
                        view! {
                            <span class="flex items-center gap-2">
                                <span class="bg-cw-yellow/20 text-cw-yellow text-xs font-semibold px-2 py-0.5 rounded">
                                    {label}
                                </span>
                                <button
                                    class="text-cw-yellow/60 text-xs underline cursor-pointer hover:text-cw-yellow"
                                    on:click=move |_| {
                                        set_role.set(None);
                                        wallet.disconnect();
                                    }
                                >
                                    "Change"
                                </button>
                            </span>
                        }
                    })}
                </div>
                <Show when=move || role.get().is_some()>
                    <ConnectWallet />
                </Show>
            </header>
            <main class="max-w-3xl mx-auto px-4 py-8">
                {move || match role.get() {
                    None => view! { <RoleSelection set_role=set_role /> }.into_any(),
                    Some(r) => {
                        if !wallet.connected.get() {
                            let label = match r {
                                Role::Customer => "customer",
                                Role::Operator => "operator",
                            };
                            view! {
                                <div class="text-center py-16">
                                    <h2 class="text-cw-blue text-xl font-semibold mb-4">
                                        "Connect Your Wallet"
                                    </h2>
                                    <p class="text-gray-500 max-w-lg mx-auto leading-relaxed">
                                        "Connect a Solana wallet to access the "
                                        {label}
                                        " dashboard."
                                    </p>
                                </div>
                            }.into_any()
                        } else {
                            match r {
                                Role::Customer => view! { <CustomerDashboard /> }.into_any(),
                                Role::Operator => view! { <OperatorDashboard /> }.into_any(),
                            }
                        }
                    }
                }}
            </main>
            <footer class="text-center py-8 text-gray-400 text-sm">
                <p>"Car Wash Credits Demo"</p>
            </footer>
        </div>
    }
}
