---
name: mdbook-docs
description: >
  Create and maintain mdBook documentation with Mermaid diagrams for the project.
  Use when writing docs, creating architecture diagrams, documenting instructions
  or accounts, or updating the mdBook structure. Triggers: "docs", "documentation",
  "mdbook", "diagram", "mermaid", "architecture diagram".
---

# mdBook + Mermaid Documentation Patterns

## Overview

The book/ directory contains an mdBook that serves as both a product showcase and technical reference. The audience is **technical evaluators** — hiring managers, CTOs, lead engineers reviewing this as a portfolio piece.

Docs: https://rust-lang.github.io/mdBook/
Mermaid: https://mermaid.js.org/

## Setup

```bash
cargo install mdbook
cargo install mdbook-mermaid

# Initialize (already done — structure exists)
cd book && mdbook build
cd book && mdbook serve  # Dev server with hot reload
```

## book.toml

```toml
[book]
title = "Car Wash Credits — Solana Program Demo"
authors = ["Tanner"]
language = "en"
src = "src"

[preprocessor.mermaid]
command = "mdbook-mermaid"

[output.html]
additional-css = ["custom.css"]
```

## SUMMARY.md Structure

```markdown
# Summary

- [Introduction](introduction.md)

# Architecture
- [System Overview](architecture/overview.md)
- [Account Model](architecture/account-model.md)
- [Instruction Flow](architecture/instructions.md)

# Getting Started
- [Prerequisites](getting-started/prerequisites.md)
- [Build the Program](getting-started/build-program.md)
- [Run Tests](getting-started/run-tests.md)
- [Run the Client](getting-started/run-client.md)

# Program Reference
- [Accounts](program/accounts.md)
- [Instructions](program/instructions.md)
- [Errors](program/errors.md)

# Client
- [Usage Guide](client/usage.md)

# Design Decisions
- [Why star_frame](decisions/why-star-frame.md)
- [Why Leptos](decisions/why-leptos.md)
```

## Mermaid Diagram Patterns

### Account Model (Entity Relationship)

```markdown
```mermaid
erDiagram
    WALLET ||--o| CUSTOMER : "creates"
    CUSTOMER ||--|| VAULT : "owns"
    ADMIN ||--o{ LOCATION : "manages"
    CONFIG ||--|| ADMIN : "controlled by"
    VAULT }o--o{ LOCATION : "redeems at"

    CONFIG {
        pubkey admin
        u64 wash_price_lamports
        pubkey treasury
    }

    CUSTOMER {
        pubkey authority
        u64 total_purchased
        u64 total_redeemed
        i64 created_at
    }

    VAULT {
        pubkey owner
        u64 balance
        i64 last_purchase_ts
        i64 last_redeem_ts
    }

    LOCATION {
        pubkey admin
        u64 location_id
        bytes32 name
        u8 is_active
        u64 total_redemptions
    }
```/
```

### Instruction Flow (Sequence Diagram)

```markdown
```mermaid
sequenceDiagram
    participant W as Wallet
    participant P as Program
    participant C as Customer PDA
    participant V as Vault PDA
    participant T as Treasury

    W->>P: PurchaseCredits(quantity: 5)
    P->>P: Verify customer exists
    P->>P: Calculate cost = price × quantity
    P->>W: Debit SOL
    P->>T: Credit SOL
    P->>V: Increment balance by 5
    P->>C: Increment total_purchased by 5
    P-->>W: Success
```/
```

### PDA Derivation (Flowchart)

```markdown
```mermaid
flowchart TD
    A[Wallet Pubkey] --> B["seeds: ['customer', wallet]"]
    B --> C[Customer PDA]
    C --> D["seeds: ['vault', customer_pda]"]
    D --> E[Vault PDA]

    F[Admin Pubkey] --> G[Config PDA]
    F --> H["seeds: ['location', admin, id_bytes]"]
    H --> I[Location PDA]

    style C fill:#FFD700
    style E fill:#FFD700
    style G fill:#1E3A5F,color:#fff
    style I fill:#1E3A5F,color:#fff
```/
```

### System Overview (Architecture)

```markdown
```mermaid
graph TB
    subgraph Client["Leptos WASM Client"]
        UI[Dashboard UI]
        RPC[RPC Service]
        TX[Transaction Builder]
    end

    subgraph Solana["Solana Network (surfpool)"]
        PROG[CarWash Program]
        ACCTS[Program Accounts]
    end

    subgraph Testing
        LITE[litesvm Tests]
        SURF[surfpool Dev]
    end

    UI --> RPC
    RPC --> TX
    TX --> PROG
    PROG --> ACCTS
    LITE --> PROG
    SURF --> PROG
    UI --> SURF
```/
```

**Note:** Replace ```/ with ``` in actual markdown (escaped here to prevent rendering issues).

## Writing Tone

- **Introduction:** What this project is, who it's for, what it demonstrates
- **Architecture:** Technical decisions explained with diagrams. Why star_frame over Anchor? Why Leptos over JS?
- **Getting Started:** Step-by-step, copy-pasteable commands
- **Reference:** Tables for accounts/instructions/errors — concise, scannable
- **Decisions:** Short essays (200-400 words) explaining engineering tradeoffs

## Decision Page Template

```markdown
# Why [Technology]

## Context
What problem needed solving.

## Options Considered
Brief list of alternatives.

## Decision
What was chosen and why.

## Tradeoffs
What was gained and what was sacrificed.

## References
Links to relevant docs/resources.
```

## Checklist

- [ ] All Mermaid diagrams render correctly with `mdbook serve`
- [ ] SUMMARY.md matches actual file structure
- [ ] Every page has content (no empty stubs)
- [ ] Getting Started section is tested end-to-end
- [ ] Decision pages explain the "why" not just the "what"
- [ ] No broken internal links
