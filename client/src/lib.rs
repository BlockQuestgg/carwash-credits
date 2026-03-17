//! Car Wash Credits — Leptos WASM client.
#![allow(dead_code, unused_imports)]

use wasm_bindgen::prelude::*;

mod app;
mod components;
mod services;

/// Initialize logging and mount the Leptos application to the document body.
#[wasm_bindgen]
pub fn start_app() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");
    leptos::mount::mount_to_body(app::App);
}
