# Why litesvm

## Context

The program needs integration tests that execute instructions against a Solana runtime. Tests must be fast, deterministic, and easy to run in CI.

## Options Considered

- **solana-test-validator** — Runs a full local validator process. Tests connect via RPC. The standard approach.
- **solana-program-test** — In-process BPF VM from the Solana SDK. No external process, but heavyweight dependency tree.
- **litesvm** — Lightweight in-process Solana VM. Minimal dependencies, fast compilation, deterministic execution.

## Decision

`litesvm` was chosen for its speed and simplicity. Combined with `surfpool` for interactive dev, it covers both automated and manual testing needs.

## Tradeoffs

**What was gained:**

- **Fast compilation** — litesvm has a fraction of the dependency tree of `solana-program-test`. Test crate compiles in seconds, not minutes.
- **In-process execution** — No external validator process to start, manage, or wait for. Tests run as regular `cargo test` with no setup.
- **Deterministic** — Clock, slot, and blockhash are fully controlled. No flaky tests from timing issues.
- **Simple API** — Create a VM, load a program, send transactions, read accounts. No RPC client abstraction layer.

**What was sacrificed:**

- **Full runtime fidelity** — litesvm simulates the Solana runtime but may not reproduce every edge case of a real validator.
- **RPC testing** — Tests don't exercise the RPC layer. Client integration testing requires surfpool or a real validator.
- **Ecosystem maturity** — Fewer examples and less documentation compared to `solana-program-test`.

## Complementary: surfpool

For interactive development and client testing, `surfpool` provides a local Solana environment that the Leptos client can connect to. This covers the gap that litesvm leaves — testing the full stack with real RPC calls.

```
litesvm  → Fast, deterministic unit/integration tests
surfpool → Interactive dev environment for client testing
```

## References

- [litesvm GitHub](https://github.com/LiteSVM/litesvm)
- [surfpool documentation](https://docs.txtx.sh/surfpool)
