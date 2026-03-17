# Client Overview

The Car Wash client is a Leptos CSR (Client-Side Rendering) application compiled to WebAssembly. It runs entirely in the browser and connects to a Solana cluster (local surfpool or devnet) via JSON-RPC.

## Role Selection

The app starts with a role selection screen. Users choose **Customer** or **Operator**, which determines the dashboard they see:

- **Customer** — Create a profile, purchase wash credits, redeem at locations, view receipts
- **Operator** — Select a location, view pending receipts, claim or expire washes

Roles can be changed at any time via the header.

## Wallet Connection

After selecting a role, users must connect a Solana wallet. The app detects installed browser wallets (Phantom, Backpack, Solflare) and presents them as options. If only one wallet is detected, it connects directly.

Wallet state is provided as context at the root `App` component, so all child components can read the connection status, address, and SOL balance reactively.

## Component Architecture

```mermaid
graph TD
    App[App]
    App --> Header[Header]
    App --> RS[RoleSelection]
    App --> CD[CustomerDashboard]
    App --> OD[OperatorDashboard]

    Header --> CW[ConnectWallet]

    CD --> VV[VaultView]
    CD --> PF[PurchaseForm]
    CD --> RB[RedeemButton - per location]
    CD --> RL[ReceiptList]
    RL --> TD2[TimeDisplay / Countdown]

    OD --> LS[Location Selector]
    OD --> PRC[PendingReceiptCard]
```

The app renders one of three states based on role and wallet connection:

1. **No role selected** — `RoleSelection` picker
2. **Role selected, wallet disconnected** — Connect wallet prompt
3. **Role selected, wallet connected** — `CustomerDashboard` or `OperatorDashboard`

## Service Layer

The `services/` module handles all data fetching, transaction building, and wallet interaction:

| Service | Responsibility |
|---------|----------------|
| `wallet.rs` | FFI bindings to the JavaScript wallet bridge — detection, connect, disconnect, sign+send |
| `rpc.rs` | Solana JSON-RPC calls — `getAccountInfo`, `getProgramAccounts`, `getBalance`, `getLatestBlockhash` |
| `accounts.rs` | Fetch and deserialize on-chain accounts using the generated SDK's `from_bytes()` |
| `transaction.rs` | Build instructions via `carwash_helpers`, serialize to JSON, dispatch through wallet bridge |

## Transaction Signing Flow

Instructions are built in Rust, signed in the browser wallet, and broadcast via RPC:

```mermaid
sequenceDiagram
    participant U as User Action
    participant L as Leptos Component
    participant T as transaction.rs
    participant W as wallet.rs (WASM)
    participant JS as wallet-bridge.ts (JS)
    participant WA as Browser Wallet
    participant RPC as Solana RPC

    U->>L: Click action button
    L->>T: Call instruction builder
    T->>T: carwash_helpers::build_*_ix()
    T->>T: Serialize to InstructionJson (base64 data)
    T->>W: sign_and_send_transaction(json)
    W->>JS: signAndSendTransaction(json)
    JS->>RPC: getLatestBlockhash()
    RPC-->>JS: blockhash
    JS->>JS: Build web3.js Transaction
    JS->>WA: signTransaction(tx)
    WA-->>JS: Signed transaction
    JS->>RPC: sendRawTransaction(bytes)
    RPC-->>JS: Signature
    JS-->>W: Signature string
    W-->>L: Result (signature or error)
    L->>L: Refresh account data
```

Key points:
- **Instructions are built in Rust** using `carwash_helpers` (shared with tests and CLI)
- **JSON serialization** bridges the WASM/JS boundary — instruction data is base64-encoded
- **The wallet adapter** (Phantom, Backpack, or Solflare) handles private key signing
- **After each transaction**, the component re-fetches account state to update the UI reactively

## File Structure

```
client/src/
├── lib.rs                      # WASM entrypoint (wasm_bindgen start_app)
├── app.rs                      # Root App component + layout shell
├── components/
│   ├── role_selection.rs       # Role enum + picker cards
│   ├── connect_wallet.rs       # WalletState context + connect button
│   ├── customer_dashboard.rs   # Customer main view
│   ├── operator_dashboard.rs   # Operator main view
│   ├── vault_view.rs           # Vault balance display
│   ├── purchase_form.rs        # Purchase quantity form
│   ├── redeem_button.rs        # Per-location redeem button
│   ├── receipt_list.rs         # Customer receipt list + countdown
│   ├── pending_receipt_card.rs # Operator receipt card + claim/expire
│   └── time_display.rs         # Timestamp formatting + countdown
└── services/
    ├── wallet.rs               # JS interop for wallet operations
    ├── rpc.rs                  # Solana JSON-RPC calls
    ├── accounts.rs             # Account fetching + deserialization
    └── transaction.rs          # Instruction building + dispatch

client/js/
├── index.ts                    # WASM init + start_app() call
└── wallet-bridge.ts            # Wallet adapter logic
```
