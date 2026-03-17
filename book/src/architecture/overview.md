# System Overview

The Car Wash Credits system consists of four layers: an on-chain Solana program, a Leptos WASM client, integration tests via litesvm, and a local dev environment powered by surfpool.

```mermaid
graph TB
    subgraph Client["Leptos WASM Client"]
        UI[Dashboard UI]
        RPC[RPC Service]
        TX[Transaction Builder]
    end

    subgraph Solana["Solana Network"]
        PROG[CarWash Program]
        ACCTS[Program Accounts]
    end

    subgraph Testing["Test & Dev"]
        LITE[litesvm Tests]
        SURF[surfpool Local Dev]
    end

    UI --> RPC
    RPC --> TX
    TX --> PROG
    PROG --> ACCTS
    LITE --> PROG
    SURF --> PROG
    UI --> SURF
```

## Data Flow

1. **Client layer** — The Leptos WASM app runs in the browser. Users connect a wallet, and the app builds and signs transactions using direct Solana JSON-RPC calls.
2. **Program layer** — The on-chain program validates accounts, checks authorization, and mutates state. All business logic lives here.
3. **Account layer** — Six account types store all program state on-chain. Fixed-size accounts use bytemuck zero-copy; variable-size accounts use `star_frame`'s `#[unsized_type]`.
4. **Test layer** — litesvm runs the program in-process for fast, deterministic integration tests. surfpool provides a local Solana environment for interactive development with the client.

## Source Layout

| Directory | Purpose |
|-----------|---------|
| `program/src/state/` | Account definitions (6 types) |
| `program/src/instructions/` | Instruction handlers (11 instructions) |
| `program/src/error.rs` | Custom error enum |
| `program/src/lib.rs` | Program entrypoint + instruction dispatch |
| `tests/src/` | litesvm integration tests |
| `client/src/` | Leptos WASM frontend |
