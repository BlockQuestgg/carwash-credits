//! Landing page with Customer / Operator role picker.

use leptos::prelude::*;

/// Role the user has chosen for this session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Purchase credits, redeem washes, view receipts.
    Customer,
    /// Select location, view pending receipts, claim washes.
    Operator,
}

/// Two-card picker shown before wallet connection.
///
/// Once a role is selected, the app renders the corresponding dashboard
/// and shows the wallet-connect button.
#[component]
pub fn RoleSelection(set_role: WriteSignal<Option<Role>>) -> impl IntoView {
    view! {
        <div class="text-center py-16">
            <h2 class="text-cw-blue text-2xl font-bold mb-2">"Welcome to Car Wash"</h2>
            <p class="text-gray-500 mb-10">"Choose how you want to use the app."</p>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-6 max-w-xl mx-auto">
                // Customer card
                <button
                    class="bg-white rounded-xl p-8 shadow-sm border-2 border-transparent hover:border-cw-blue transition cursor-pointer text-left"
                    on:click=move |_| set_role.set(Some(Role::Customer))
                >
                    <h3 class="text-cw-blue text-lg font-bold mb-2">"Customer"</h3>
                    <p class="text-gray-500 text-sm leading-relaxed">
                        "Purchase wash credits, redeem at locations, and track your receipts."
                    </p>
                </button>

                // Operator card
                <button
                    class="bg-white rounded-xl p-8 shadow-sm border-2 border-transparent hover:border-cw-blue transition cursor-pointer text-left"
                    on:click=move |_| set_role.set(Some(Role::Operator))
                >
                    <h3 class="text-cw-blue text-lg font-bold mb-2">"Operator"</h3>
                    <p class="text-gray-500 text-sm leading-relaxed">
                        "Select a wash location, view pending receipts, and claim completed washes."
                    </p>
                </button>
            </div>
        </div>
    }
}
