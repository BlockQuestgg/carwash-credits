# Prerequisites

Before building and running the project, install the following tools.

## Required

### Rust

Install via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Solana CLI + cargo-build-sbf

Install the Solana CLI tools, which include `cargo-build-sbf` for compiling programs to the BPF target:

```bash
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
```

Verify:

```bash
cargo build-sbf --version
```

### surfpool

Local Solana development environment. Install from [surfpool docs](https://docs.txtx.sh/surfpool):

```bash
cargo install surfpool
```

### wasm-pack

Compiles Rust to WASM for the Leptos client:

```bash
cargo install wasm-pack
```

### pnpm

JavaScript package manager and Vite build runner for the client:

```bash
# Install via corepack (bundled with Node.js ≥ 16.13)
corepack enable && corepack prepare pnpm@latest --activate
```

### mdBook + mdbook-mermaid

Documentation build tools:

```bash
cargo install mdbook
cargo install mdbook-mermaid
```

## Verify Installation

```bash
rustc --version          # Rust compiler
cargo build-sbf --version # Solana BPF compiler
surfpool --version       # Local Solana dev environment
wasm-pack --version      # Rust → WASM compiler
pnpm --version           # JavaScript package manager
mdbook --version         # Documentation builder
```
