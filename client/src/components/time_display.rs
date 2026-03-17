//! Shared time formatting and countdown utilities for receipt display.

use leptos::prelude::*;

/// Format a unix timestamp (seconds) as a human-readable local date/time string.
///
/// Uses `js_sys::Date` so it respects the browser's timezone.
pub fn format_timestamp(ts: i64) -> String {
    if ts == 0 {
        return "\u{2014}".to_string(); // em-dash
    }
    let date = js_sys::Date::new_0();
    date.set_time((ts as f64) * 1000.0);
    // toLocaleString() gives e.g. "2/22/2026, 10:12:48 AM"
    date.to_locale_string("en-US", &wasm_bindgen::JsValue::UNDEFINED)
        .as_string()
        .unwrap_or_else(|| ts.to_string())
}

/// Get the current unix timestamp in seconds from the browser clock.
fn now_secs() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

/// Format a duration in seconds as a human-readable countdown string.
fn format_duration(secs: i64) -> String {
    if secs <= 0 {
        return "expired".to_string();
    }
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    let s = secs % 60;
    if hours > 0 {
        format!("{}h {}m {}s", hours, mins, s)
    } else if mins > 0 {
        format!("{}m {}s", mins, s)
    } else {
        format!("{}s", s)
    }
}

/// A live countdown timer that ticks every second until expiry.
///
/// Shows "Xh Ym Zs" while counting down, then "expired" once past.
#[component]
pub fn Countdown(
    /// The unix timestamp (seconds) when the receipt expires.
    expires_at: i64,
) -> impl IntoView {
    let remaining = RwSignal::new(expires_at - now_secs());

    // Tick every second
    let handle = leptos::task::spawn_local(async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(1_000).await;
            let r = expires_at - now_secs();
            remaining.set(r);
            if r <= 0 {
                break;
            }
        }
    });

    // Clean up is handled by the async task completing when r <= 0
    let _ = handle;

    view! {
        <span class=move || {
            if remaining.get() <= 0 {
                "text-red-500 font-semibold"
            } else if remaining.get() < 60 {
                "text-orange-500 font-semibold"
            } else {
                ""
            }
        }>
            {move || format_duration(remaining.get())}
        </span>
    }
}
