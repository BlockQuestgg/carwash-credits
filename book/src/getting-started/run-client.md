# Run the Client

The Leptos WASM client runs in the browser and connects to a local Solana environment via surfpool.

## Start the Dev Environment

You need two terminals:

**Terminal 1 — Start surfpool:**

```bash
surfpool
```

This starts a local Solana environment that the client can connect to. surfpool configuration is in `Surfpool.toml` at the project root.

**Terminal 2 — Start the client:**

```bash
cd client && pnpm run dev
```

This builds the Rust code to WASM via wasm-pack, then starts a Vite dev server.

**Terminal 3 — Seed program data:**

```bash
just seed
```

This deploys the program and creates sample locations, operators, and customers with wash credits.

## Wallet Setup

The `just seed` command generates dev keypairs in `tools/cli/.keys/` (admin, treasury, customers, operators). To interact with the client UI, import a customer wallet into [Backpack](https://backpack.app/):

1. Run `just seed` — this creates keypair files like `customer_0.json` in `tools/cli/.keys/`
2. Open Backpack and switch to **Localnet** (Settings → Developer → change network)
3. Import a keypair: Settings → Wallets → Add Wallet → Import Private Key
4. Paste the contents of a keypair file (e.g. `tools/cli/.keys/customer_0.json`)
5. Fund the wallet if needed:

```bash
just airdrop <wallet-pubkey>          # airdrops 1 SOL
just airdrop <wallet-pubkey> 5        # airdrops 5 SOL
```

The seeded customer wallets already have SOL and wash credits, so you can immediately test the redemption flow in the UI.

## What Happens

1. `surfpool` starts a local Solana-compatible environment
2. `just seed` deploys the program and creates sample data
3. `pnpm run dev` compiles the Leptos CSR app to WebAssembly (wasm-pack) and serves it with Vite
4. The browser loads the WASM bundle and connects to surfpool's RPC endpoint
5. Users connect a wallet (with an imported dev keypair) and interact with the program

## Client Architecture

The client is a Leptos CSR (Client-Side Rendering) app compiled entirely to WASM:

- **Components** in `client/src/components/` — UI elements
- **Services** in `client/src/services/` — RPC calls and transaction building
- **State** — Leptos signals for reactive updates
- **Wallet** — Browser wallet connection

> For detailed customer and operator flow documentation, see the [Client section](../client/overview.md).
