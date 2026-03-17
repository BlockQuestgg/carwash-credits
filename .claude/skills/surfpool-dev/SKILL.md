---
name: surfpool-dev
description: >
  Configure and use surfpool as the local Solana development environment.
  Use when setting up local dev, deploying programs to local network,
  using cheatcodes, or running the client against a local validator.
  Triggers: "surfpool", "local dev", "localnet", "dev environment", "Surfpool.toml".
---

# Surfpool Local Development

## Overview

Surfpool is a drop-in replacement for `solana-test-validator` with mainnet forking, cheatcodes, and a built-in dashboard.
Docs: https://docs.surfpool.run
For complete LLM integration docs: https://www.surfpool.run/llms.txt

## Install

```bash
curl -sL https://run.surfpool.run/ | bash
```

## Basic Usage

```bash
# Start surfpool in the project root (detects Surfpool.toml)
surfpool

# Dashboard available at http://localhost:8488
# RPC available at http://localhost:8899
```

## Surfpool.toml Configuration

Create `Surfpool.toml` in the project root:

```toml
[network]
# Start with a clean local network (no mainnet fork for this demo)
rpc_url = "http://localhost:8899"

[programs]
# Deploy our program on startup
carwash = { path = "program/target/deploy/carwash.so" }
```

**Note:** Surfpool.toml format may vary — consult `https://docs.surfpool.run` for current schema. Fetch `https://www.surfpool.run/llms.txt` for the most up-to-date integration docs.

## Cheatcodes (Surfnet RPC Methods)

These are additional RPC methods beyond standard Solana:

```bash
# Airdrop SOL to a wallet
curl -X POST localhost:8899 -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"surfnet_setAccount","params":[...]}'

# Time travel — advance the clock
curl -X POST localhost:8899 -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"surfnet_timeTravel","params":[...]}'

# Reset network state
curl -X POST localhost:8899 -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"surfnet_resetNetwork","params":[]}'
```

## Workflow: Program Dev + Client Testing

1. Build the program: `cd program && cargo build-sbf`
2. Start surfpool: `surfpool` (auto-deploys from Surfpool.toml)
3. In another terminal: `cd client && pnpm run dev`
4. Open browser to client (default: http://localhost:5173)
5. Client talks to surfpool RPC at localhost:8899

## When to Use Surfpool vs LiteSVM

| Scenario | Tool |
|----------|------|
| Fast unit tests (CI, TDD) | litesvm |
| Interactive client testing | surfpool |
| Debugging with dashboard | surfpool |
| Testing account state transitions | litesvm |
| Full integration testing with UI | surfpool |

## Key Principle

Use **litesvm** for automated tests (fast, deterministic, in-process).
Use **surfpool** for manual/interactive testing with the Leptos client.
