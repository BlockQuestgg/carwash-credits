# Introduction

Car Wash Credits is a Solana blockchain program that takes a real-world business concept — prepaid car wash credits — and implements it as an on-chain program with a full-stack Rust architecture.

> **Note:** This is a workshop/tutorial example demonstrating Solana program development.

## What It Does

Wallets create anonymous customer profiles, purchase wash credits into a vault, and redeem credits at car wash locations through a two-phase operator claim flow. The system handles the full lifecycle: purchasing, escrowing, claiming, and expiration of wash credits.

## Who It's For

Technical evaluators — hiring managers, CTOs, and lead engineers — reviewing this as a portfolio piece that demonstrates blockchain product development skills.

## Key Differentiator

The entire stack is Rust:

| Layer | Technology | Why |
|-------|-----------|-----|
| **On-chain program** | `star_frame` (native Solana) | Zero-copy accounts, no IDL overhead |
| **Frontend client** | Leptos (CSR WASM) | Type-safe, reactive, compiles to WebAssembly |
| **Integration tests** | `litesvm` + `surfpool` | In-process Solana VM, fast and deterministic |
| **Documentation** | mdBook + Mermaid | Diagrams rendered from code blocks |

No JavaScript. No Anchor. No external test validators. One language across every layer.

## Project Structure

```
carwash/
├── program/        # Solana program (star_frame, native)
├── tests/          # litesvm integration tests
├── client/         # Leptos WASM frontend (CSR)
├── crates/
│   ├── carwash-helpers/      # Shared PDA derivation + instruction builders
│   └── generated/
│       └── carwash-sdk/ # Codama-generated Rust SDK
├── tools/
│   ├── cli/                     # CLI seed tool (just seed)
│   └── generate-sdks/           # Codama SDK generation
└── book/           # This mdBook documentation
```

## Quick Start

```bash
# Build the on-chain program
cd program && cargo build-sbf

# Run integration tests
just test

# Start the dev environment
just surfpool                     # Terminal 1: local Solana
just seed                         # Terminal 2: seed program data
cd client && pnpm run dev         # Terminal 3: WASM client
```
