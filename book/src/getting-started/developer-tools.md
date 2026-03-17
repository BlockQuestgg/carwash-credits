# Developer Tools

This project uses [`just`](https://github.com/casey/just) as a command runner and [`tokei`](https://github.com/XAMPPRocky/tokei) for code statistics. Neither is required — every `just` recipe maps to standard commands you can run directly.

## Install

```bash
# just — command runner
cargo install just

# tokei — code statistics
cargo install tokei
```

## Quick Reference

Run `just` with no arguments to see all available commands:

```bash
just
```

### Build & Check

| just command | Raw command | Description |
|---|---|---|
| `just check` | `cargo check --workspace` | Check all crates compile |
| `just check-program` | `cargo check -p carwash` | Check program only |
| `just build-program` | `cd program && cargo build-sbf` | Build BPF binary |
| `just build-client` | `cd client && pnpm run build` | Build WASM client |
| `just idl` | `cargo test -p carwash --features idl ...` | Generate Codama IDL from program |
| `just generate-sdk` | `cd tools/generate-sdks && npm install && npx tsx ...` | Generate Rust SDK from IDL |

### Test

| just command | Raw command | Description |
|---|---|---|
| `just test` | `cargo test -p carwash-tests` | Run all tests |
| `just test-one <name>` | `cargo test -p carwash-tests <name>` | Run one test by name |
| `just test-verbose` | `cargo test -p carwash-tests -- --nocapture` | Tests with output |
| `just test-full` | build-program + test | Build then test |

### Development

| just command | Raw command | Description |
|---|---|---|
| `just dev` | `cd client && pnpm run dev` | Leptos dev server (Vite) |
| `just surfpool` | `surfpool start --offline --no-tui` | Start local Solana validator |
| `just seed` | `cargo run -p carwash-cli -- setup` | Seed program data on running Surfpool |
| `just airdrop <wallet> [sol]` | `solana airdrop` | Airdrop SOL (default 1) |
| `just tx <sig>` | Earl `solana.get_transaction` | Inspect a transaction |

### Code Quality

| just command | Raw command | Description |
|---|---|---|
| `just fmt` | `cargo fmt --all` | Format all code |
| `just fmt-check` | `cargo fmt --all -- --check` | Check formatting |
| `just clippy` | `cargo clippy --workspace -- -D warnings` | Lint all crates |

### Documentation

| just command | Raw command | Description |
|---|---|---|
| `just book-build` | `cd book && mdbook build` | Build mdBook |
| `just book-serve` | `cd book && mdbook serve --open` | Serve with hot-reload |

### Code Statistics

| just command | Raw command | Description |
|---|---|---|
| `just loc` | `tokei` | Full workspace line counts |
| `just loc-program` | `tokei program/` | Program crate only |
| `just loc-tests` | `tokei tests/` | Tests crate only |
| `just loc-client` | `tokei client/` | Client crate only |
| `just loc-files` | `tokei --files` | Per-file breakdown |

### Setup & Clean

| just command | Raw command | Description |
|---|---|---|
| `just setup` | install-wasm-tools + install-docs-tools | Full tooling setup |
| `just clean` | `cargo clean` + rm dist/book | Remove all build artifacts |

## Code Statistics (v1 snapshot)

As of the initial build:

```
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
 Language        Files    Lines     Code  Comments
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
 Rust              47     3085     2541       126
 Markdown          19     1359        0      1012
 CSS                1       80       64         4
 TOML               6       83       75         0
 HTML                1       41       41         0
 Just                1      166       67        60
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

### Breakdown by crate

| Crate | Rust Files | Lines of Code | Purpose |
|-------|-----------|---------------|---------|
| `program/` | 20 | ~1,100 | Solana program (accounts + instructions) |
| `tests/` | 15 | ~1,730 | litesvm integration tests |
| `client/` | 11 | ~500 | Leptos WASM frontend |
| `crates/carwash-helpers/` | 1 | ~350 | Shared PDA derivation + instruction builders |
| `tools/cli/` | 4 | ~300 | CLI seed tool for Surfpool dev |
| `book/` | 16 pages | ~1,000 | mdBook documentation |
