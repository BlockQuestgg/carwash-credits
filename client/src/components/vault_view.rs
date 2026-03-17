//! Vault balance display component.

use leptos::prelude::*;

/// Data read from the on-chain Vault account.
#[derive(Clone, Debug, Default)]
pub struct VaultData {
    /// Available (spendable) wash credits.
    pub balance: u64,
    /// Credits currently locked in pending receipts.
    pub escrowed: u64,
    /// Lifetime credits purchased.
    pub total_purchased: u64,
    /// Lifetime credits redeemed (claimed).
    pub total_redeemed: u64,
}

/// Displays the customer's wash credit vault.
///
/// Shows available balance, escrowed amount, and lifetime stats.
#[component]
pub fn VaultView(
    /// Reactive vault data signal.
    vault: Signal<Option<VaultData>>,
) -> impl IntoView {
    view! {
        <div class="bg-white rounded-xl p-6 shadow-sm">
            <h2 class="text-cw-blue font-semibold mb-4">"Your Wash Vault"</h2>
            {move || match vault.get() {
                None => view! {
                    <p class="text-gray-400 italic">"No vault found. Purchase credits to get started."</p>
                }.into_any(),
                Some(data) => view! {
                    <div class="flex justify-between items-baseline mb-3">
                        <span class="font-semibold text-gray-600">"Available Credits"</span>
                        <span class="text-4xl font-bold text-cw-blue">{data.balance}</span>
                    </div>
                    <div class="flex justify-between items-baseline mb-4 pb-4 border-b border-gray-200">
                        <span class="text-gray-400">"Escrowed"</span>
                        <span class="text-lg text-gray-400">{data.escrowed}</span>
                    </div>
                    <div class="flex gap-8 text-sm text-gray-400">
                        <span>"Lifetime Purchased: " {data.total_purchased}</span>
                        <span>"Lifetime Redeemed: " {data.total_redeemed}</span>
                    </div>
                }.into_any(),
            }}
        </div>
    }
}
