# Build the Program

The on-chain program compiles to the Solana BPF target using `cargo-build-sbf`.

## Build

```bash
cd program && cargo build-sbf
```

This produces the compiled `.so` file that can be deployed to a Solana cluster.

## What Happens

1. `cargo-build-sbf` cross-compiles the program crate to the `bpf` target
2. The output is a shared object (`.so`) file in `target/deploy/`
3. This file is what gets deployed on-chain (or loaded by litesvm / surfpool for testing)

## Common Issues

**Missing `cargo-build-sbf`** — Install the Solana CLI tools. See [Prerequisites](../getting-started/prerequisites.md).

**Compilation errors** — The program uses `star_frame` ^0.27 with bytemuck zero-copy accounts. Ensure your Rust toolchain is up to date:

```bash
rustup update
```
