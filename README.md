# Car Wash Credits

A Solana blockchain program that takes a real-world business concept — prepaid car wash credits — and implements it as an on-chain program with a full-stack Rust architecture.

> **Note:** This is a workshop/tutorial example demonstrating Solana program development with a full-stack Rust architecture.

## What It Does

Wallets create anonymous customer profiles, purchase wash credits into a vault, and redeem credits at car wash locations through a two-phase operator claim flow.

## Tech Stack

| Layer | Technology |
|-------|-----------|
| On-chain program | [star_frame](https://github.com/staratlasmeta/star_frame) (native Solana, not Anchor) |
| Frontend | [Leptos](https://leptos.dev/) CSR compiled to WASM |
| Tests | [litesvm](https://github.com/LiteSVM/litesvm) + [surfpool](https://github.com/txtx/surfpool) |
| Docs | [mdBook](https://rust-lang.github.io/mdBook/) + [Mermaid](https://mermaid.js.org/) |

## Prerequisites

- Rust + `cargo build-sbf` ([Solana CLI tools](https://solana.com/docs/intro/installation))
- [just](https://github.com/casey/just) (command runner)
- [Node.js](https://nodejs.org/) + [pnpm](https://pnpm.io/) (for client build tooling)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/) (for compiling client to WASM)
- [surfpool](https://github.com/txtx/surfpool) (for local dev environment)

```bash
# Install Rust/WASM tooling and mdBook
just setup
```

## Quick Start

```bash
# Build the on-chain program
just build-program

# Run integration tests
just test

# Start the dev environment (3 terminals)
just surfpool                     # Terminal 1: local Solana
just seed                         # Terminal 2: deploy + seed program data
cd client && pnpm install && pnpm run dev   # Terminal 3: WASM client
```

### Wallet Setup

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

## Documentation

The project includes comprehensive mdBook documentation covering architecture, account model, instruction flows, client operations, and design decisions — all with Mermaid diagrams.

```bash
# Install mdBook + Mermaid preprocessor (included in `just setup`)
cargo install mdbook mdbook-mermaid

# Build and open the docs
just book-serve
```

Then open [http://localhost:3000](http://localhost:3000) in your browser.

## Project Structure

```
carwash/
├── program/           Solana program (star_frame)
├── tests/             litesvm integration tests
├── client/            Leptos WASM frontend
├── crates/
│   ├── carwash-helpers/        Shared PDA derivation + instruction builders
│   └── generated/
│       └── carwash-sdk/   Codama-generated Rust SDK
├── tools/
│   ├── cli/                       CLI seed tool
│   └── generate-sdks/             Codama SDK generation
└── book/              mdBook documentation
```

## License

This project is a demo. No license has been specified.
