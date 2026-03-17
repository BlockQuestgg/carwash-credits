# Car Wash Credits — Development Commands

# Default recipe - show available commands
default:
    @just --list

# =============================================================================
# Program
# =============================================================================

# Check the Solana program compiles
check-program:
    cargo check -p carwash

# Build the Solana program (BPF target)
build-program:
    cd program && cargo build-sbf

# Generate the program IDL (Codama format)
idl:
    cargo test -p carwash --features idl -- generate_idl --nocapture

# Generate Rust SDK from program IDL
generate-sdk:
    cd tools/generate-sdks && npm install && npx tsx src/generate.mts

# Run clippy on the program
clippy-program:
    cargo clippy -p carwash -- -D warnings

# =============================================================================
# Tests
# =============================================================================

# Run all litesvm integration tests (builds program first)
test: build-program
    cargo test -p carwash-tests

# Run a specific test by name
test-one name:
    cargo test -p carwash-tests {{name}}

# Run tests with output shown
test-verbose:
    cargo test -p carwash-tests -- --nocapture

# Build program then run tests
test-full: build-program test

# =============================================================================
# Client (Leptos WASM via Vite + wasm-pack)
# =============================================================================

# Build the WASM package
build-wasm:
    cd client && pnpm run build:wasm

# Serve the client with Vite dev server
dev:
    cd client && pnpm run dev

# Build the client for production
build-client:
    cd client && pnpm run build

# =============================================================================
# Surfpool (Local Dev)
# =============================================================================

# Start surfpool local validator
surfpool:
    surfpool start --offline --no-tui

# Seed program data on a running Surfpool instance
seed:
    cargo run -p carwash-cli -- setup

# Airdrop SOL to a wallet on local Surfpool (default 1 SOL)
airdrop wallet sol="1":
    solana airdrop {{sol}} {{wallet}} --url http://localhost:8899

# Get transaction details from local Surfpool
tx sig:
    earl call --yes --json solana.get_transaction --signature {{sig}}

# =============================================================================
# CI
# =============================================================================

# Run all checks: workspace check, build-sbf, tests, docs
ci: check build-program test book-build
    @echo "All checks passed!"

# =============================================================================
# Rust (Workspace)
# =============================================================================

# Check all workspace crates
check:
    cargo check --workspace

# Run clippy on all crates
clippy:
    cargo clippy --workspace -- -D warnings

# Format all code
fmt:
    cargo fmt --all

# Format check (no changes)
fmt-check:
    cargo fmt --all -- --check

# =============================================================================
# Documentation (mdBook)
# =============================================================================

# Build the mdBook documentation
book-build:
    cd book && mdbook build

# Serve book locally with hot-reload
book-serve:
    cd book && mdbook serve --open

# =============================================================================
# Setup
# =============================================================================

# Full setup - install all required tooling
setup: install-wasm-tools install-docs-tools
    @echo "Setup complete!"

# Install Rust WASM tooling
install-wasm-tools:
    rustup target add wasm32-unknown-unknown
    cargo install wasm-pack

# Install documentation tooling
install-docs-tools:
    cargo install mdbook
    cargo install mdbook-mermaid

# =============================================================================
# Code Analysis (tokei)
# =============================================================================

# Show lines of code statistics
loc:
    tokei

# Show lines of code for program only
loc-program:
    tokei program/

# Show lines of code for tests only
loc-tests:
    tokei tests/

# Show lines of code for client only
loc-client:
    tokei client/

# Show detailed per-file statistics
loc-files:
    tokei --files

# =============================================================================
# Clean
# =============================================================================

# Clean Rust build artifacts
clean-rust:
    cargo clean

# Clean client artifacts
clean-client:
    rm -rf client/dist client/pkg client/node_modules

# Clean all build artifacts
clean: clean-rust clean-client
    rm -rf book/book
