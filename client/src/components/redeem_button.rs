//! Button to redeem a wash at a location.

use leptos::prelude::*;
use carwash_sdk::accounts::LocationAccount;
use solana_pubkey::Pubkey;

/// Extract a UTF-8 location name from the null-padded 32-byte array.
pub fn location_name_str(name: &[u8; 32]) -> String {
    let end = name.iter().position(|&b| b == 0).unwrap_or(32);
    String::from_utf8_lossy(&name[..end]).to_string()
}

/// Button that initiates a wash redemption at the selected location.
///
/// Sends the location pubkey to the callback so the parent can build
/// the `RedeemWash` transaction.
#[component]
pub fn RedeemButton(
    /// The on-chain address of the location PDA.
    location_pubkey: Pubkey,
    /// The deserialized location account.
    location: LocationAccount,
    /// Whether the customer has credits available to redeem.
    has_credits: Signal<bool>,
    /// Callback invoked with the location pubkey on click.
    on_redeem: Callback<Pubkey>,
) -> impl IntoView {
    let name = location_name_str(&location.name);
    let is_active = location.is_active == 1;

    let on_click = move |_| {
        on_redeem.run(location_pubkey);
    };

    view! {
        <button
            class="block w-full bg-cw-blue text-white py-2 rounded-md font-semibold cursor-pointer mb-2 transition-opacity hover:opacity-85 disabled:opacity-40 disabled:cursor-not-allowed"
            on:click=on_click
            disabled=move || !has_credits.get() || !is_active
        >
            {format!("Redeem at {}", name)}
        </button>
    }
}
