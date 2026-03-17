---
name: leptos-client
description: >
  Build the Leptos WASM frontend for the CarWash wash credit dashboard.
  Use when creating UI components, handling wallet connections, building
  Solana transactions in the browser, or working with Leptos signals/reactivity.
  Triggers: "client", "frontend", "UI", "component", "Leptos", "WASM", "wallet".
---

# Leptos Client Patterns

## Overview

The client is a Leptos CSR (Client-Side Rendering) app compiled to WASM. It provides a dashboard for interacting with the CarWash Solana program.
Docs: https://leptos.dev/

## Project Setup

```toml
# client/Cargo.toml
[package]
name = "carwash-client"
version = "0.1.0"
edition = "2021"

[dependencies]
leptos = { version = "0.8", features = ["csr"] }
gloo-net = "0.6"           # HTTP requests to Solana RPC
serde = { version = "1", features = ["derive"] }
serde_json = "1"
wasm-bindgen = "0.2"
web-sys = { version = "0.3", features = ["console"] }
js-sys = "0.3"
base64 = "0.22"
borsh = { version = "1", features = ["derive"] }
```

Build with wasm-pack + Vite:
```bash
pnpm install              # Install JS deps (first time)
pnpm run dev              # Build WASM + Vite dev server
pnpm run build            # Production build (WASM + Vite)
pnpm run build:wasm       # Rebuild WASM only
```

## Styling (Tailwind CSS v4)

The client uses **Tailwind CSS v4** via the `@tailwindcss/vite` plugin. No PostCSS config, no `tailwind.config.js` — Tailwind v4 auto-detects classes in all source files (including `.rs`).

```css
/* client/style.css */
@import "tailwindcss";

@theme {
    --color-cw-yellow: #FFD700;
    --color-cw-blue: #1E3A5F;
    --color-cw-light: #F5F5F5;
    --color-cw-dark: #2E2E2E;
}
```

Brand colors are available as Tailwind utilities: `bg-cw-blue`, `text-cw-yellow`, etc.

**Rules:**
- Use Tailwind utility classes directly in `view!` macro `class` attributes
- No separate CSS files per component — all styling is inline via utilities
- Use `@theme` in `style.css` for brand colors and design tokens
- Responsive: use `sm:`, `md:`, `lg:` prefixes (e.g. `grid-cols-1 sm:grid-cols-2`)

## client/index.html

```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Car Wash Credits</title>
    <link rel="stylesheet" href="/style.css" />
</head>
<body>
    <div id="app"></div>
    <script type="module" src="/js/index.ts"></script>
</body>
</html>
```

## App Structure

```rust
// client/src/lib.rs
use wasm_bindgen::prelude::*;
mod app;
mod components;
mod services;

#[wasm_bindgen]
pub fn start_app() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");
    leptos::mount::mount_to_body(app::App);
}
```

```rust
// client/src/app.rs
use leptos::prelude::*;
use crate::components::*;

#[component]
pub fn App() -> impl IntoView {
    // Global state signals
    let (wallet, set_wallet) = signal(None::<String>);
    let (customer, set_customer) = signal(None::<CustomerData>);

    view! {
        <div class="app">
            <header>
                <h1>"Car Wash Credits"</h1>
                <ConnectWallet wallet=wallet set_wallet=set_wallet />
            </header>
            <main>
                <Show when=move || wallet.get().is_some()>
                    <CustomerDashboard wallet=wallet customer=customer set_customer=set_customer />
                </Show>
            </main>
        </div>
    }
}
```

## Component Patterns

Each component is a separate file in `components/`:

```rust
// components/vault_view.rs
use leptos::prelude::*;

#[component]
pub fn VaultView(
    #[prop(into)] balance: Signal<u64>,
    #[prop(into)] total_purchased: Signal<u64>,
    #[prop(into)] total_redeemed: Signal<u64>,
) -> impl IntoView {
    view! {
        <div class="vault-view">
            <h2>"Your Wash Vault"</h2>
            <div class="balance">
                <span class="label">"Available Credits"</span>
                <span class="value">{move || balance.get()}</span>
            </div>
            <div class="stats">
                <span>"Purchased: " {move || total_purchased.get()}</span>
                <span>"Redeemed: " {move || total_redeemed.get()}</span>
            </div>
        </div>
    }
}
```

## Wallet Connection (Real Adapters)

The client connects to real Solana wallets (Phantom, Backpack, Solflare) via `@solana/wallet-adapter-*` npm packages. The JS bridge (`client/js/wallet-bridge.ts`) detects which wallet extension is installed and exposes a `window.walletBridge` object consumed by the Leptos WASM layer via `wasm_bindgen`.

**npm dependencies:**
- `@solana/wallet-adapter-base` — core adapter interface
- `@solana/wallet-adapter-phantom` — Phantom adapter
- `@solana/wallet-adapter-solflare` — Solflare adapter
- `@solana/wallet-adapter-backpack` — Backpack adapter (deprecated; Backpack now auto-registers via Wallet Standard, but explicit adapter kept as fallback)
- `@solana/web3.js` — PublicKey type needed by adapters
- `vite-plugin-node-polyfills` — provides Buffer/process/global that web3.js needs in browser

**Bridge interface** (unchanged from mock era — Rust side needs no changes):
```typescript
interface WalletBridge {
  connect(): Promise<string>;    // Returns base58 public key
  disconnect(): Promise<void>;
  getAddress(): string | null;
  isConnected(): boolean;
}
```

**Detection order:** Phantom → Backpack → Solflare. Throws descriptive error if none found.

**Rust side** (`services/wallet.rs`, `components/connect_wallet.rs`) uses `wasm_bindgen` to call `window.walletBridge.connect()` etc. No changes needed when swapping mock → real.

## Solana RPC Calls

```rust
// services/rpc.rs

use gloo_net::http::Request;
use serde_json::{json, Value};

const RPC_URL: &str = "http://localhost:8899"; // surfpool

pub async fn get_account_info(pubkey: &str) -> Result<Value, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getAccountInfo",
        "params": [pubkey, {"encoding": "base64"}]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .unwrap()
        .send()
        .await
        .map_err(|e| e.to_string())?;

    resp.json::<Value>().await.map_err(|e| e.to_string())
}

pub async fn send_transaction(tx_base64: &str) -> Result<String, String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "sendTransaction",
        "params": [tx_base64, {"encoding": "base64"}]
    });

    let resp = Request::post(RPC_URL)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .unwrap()
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let result: Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(result["result"].as_str().unwrap_or("").to_string())
}
```

## Component Styling Example

Use Tailwind utilities inline in `view!` macros. Brand colors from `@theme` are usable as `bg-cw-blue`, `text-cw-yellow`, etc:

```rust
view! {
    <header class="bg-cw-blue text-cw-yellow px-8 py-4 flex justify-between items-center">
        <h1 class="text-2xl font-bold">"Car Wash Credits"</h1>
    </header>
    <div class="bg-white rounded-xl p-6 shadow-sm">
        <h2 class="text-cw-blue font-semibold mb-4">"Your Wash Vault"</h2>
    </div>
}
```

## Checklist

- [ ] CSR mode only — no SSR
- [ ] Real wallet adapters (Phantom, Backpack, Solflare) via JS bridge
- [ ] All RPC calls go through `services/rpc.rs`
- [ ] Components are reactive using Leptos signals
- [ ] Compiled and tested with `pnpm run dev`
- [ ] Documented in mdBook with usage instructions
