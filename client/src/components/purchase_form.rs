//! Form for purchasing wash credits.

use leptos::prelude::*;
use carwash_sdk::accounts::CarWashStateAccount;

/// Form that lets the customer specify a quantity of wash credits to buy.
///
/// Reads `wash_price_lamports` from the state account to display the
/// total SOL cost. Invokes the callback with the desired quantity.
#[component]
pub fn PurchaseForm(
    /// Callback invoked with the desired quantity when the user submits.
    on_purchase: Callback<u64>,
    /// The global program state (for price info).
    state: RwSignal<Option<CarWashStateAccount>>,
) -> impl IntoView {
    let (quantity, set_quantity) = signal(1u64);
    let (submitting, set_submitting) = signal(false);

    let price_lamports =
        Signal::derive(move || state.get().map(|s| s.wash_price_lamports).unwrap_or(0));

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let qty = quantity.get();
        if qty == 0 {
            return;
        }
        set_submitting.set(true);
        on_purchase.run(qty);
        // The callback spawns an async task; submitting state will
        // reset when the page refreshes after transaction completes.
        set_submitting.set(false);
    };

    view! {
        <form class="bg-white rounded-xl p-6 shadow-sm" on:submit=on_submit>
            <h3 class="text-cw-blue font-semibold mb-4">"Purchase Wash Credits"</h3>
            <div class="flex flex-col gap-1 mb-4">
                <label for="qty" class="font-semibold text-sm text-gray-600">"Quantity"</label>
                <input
                    id="qty"
                    type="number"
                    min="1"
                    class="px-3 py-2 border border-gray-200 rounded-md text-base"
                    prop:value=move || quantity.get().to_string()
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<u64>() {
                            set_quantity.set(v);
                        }
                    }
                />
            </div>

            // Price breakdown
            <div class="text-sm text-gray-500 mb-4">
                {move || {
                    let price = price_lamports.get();
                    let qty = quantity.get();
                    let total = price.saturating_mul(qty);
                    let sol = total as f64 / 1_000_000_000.0;
                    format!(
                        "{} credit{} x {} SOL = {:.4} SOL total",
                        qty,
                        if qty == 1 { "" } else { "s" },
                        price as f64 / 1_000_000_000.0,
                        sol
                    )
                }}
            </div>

            <button
                type="submit"
                class="w-full bg-green-600 text-white py-2 rounded-md font-semibold cursor-pointer transition-opacity hover:opacity-85 disabled:opacity-50 disabled:cursor-not-allowed"
                disabled=move || submitting.get()
            >
                {move || if submitting.get() { "Purchasing..." } else { "Buy Credits" }}
            </button>
        </form>
    }
}
