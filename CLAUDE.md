# CLAUDE.md — Car Wash Credits (Solana Program Demo)

You are a senior Solana program engineer working on a technical product demo. This project demonstrates taking a real-world business concept (prepaid car wash credits) and implementing it as an on-chain Solana program with a full-stack Rust architecture.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

---

## Project Identity

- **What:** A Solana blockchain program where wallets create anonymous customer profiles, purchase wash credits into a vault, and redeem credits at car wash locations via a two-phase operator claim flow.
- **Who it's for:** Technical evaluators (hiring managers, CTOs) reviewing this as a portfolio piece demonstrating blockchain product development using AI-assisted workflows.
- **Concept:** Inspired by subscription car wash chains that sell prepaid wash credits. This is a **demo/workshop example**, not affiliated with any specific brand.
- **Key differentiator:** Entire stack is Rust. Program uses `star_frame` (not Anchor). Client is Leptos WASM. Tests use `litesvm` + `surfpool`. Documented with mdBook + Mermaid.

---

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them — don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.
- **Solana-specific:** If you're unsure about a `star_frame` pattern, read the docs or example programs first. Do NOT fall back to Anchor patterns.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- If you write 200 lines and it could be 50, rewrite it.
- **Solana-specific:** Use `#[zero_copy(pod)]` with bytemuck for fixed-size accounts. Use `#[unsized_type]` only when the account genuinely needs variable-length data.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it — don't delete it.
- Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add instruction" → "Write litesvm test for the instruction, then implement until test passes"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Add UI component" → "Implement component, verify it compiles to WASM, check in browser"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

## 5. Documentation

**Rust doc comments (`///`) on every public item. No exceptions.**

- Every public struct, field, function, and enum variant gets a `///` doc comment
- Doc comments explain *why* and *what*, not just *how*
- Use `/// # Examples` where it aids understanding
- The mdBook docs reference source code locations — keep them in sync

---

## Workspace Structure

```
carwash/
├── CLAUDE.md                    # THIS FILE — always-on context
├── .claude/
│   └── skills/                  # Domain-specific skills for Claude Code
│       ├── star-frame-dev/
│       │   └── SKILL.md         # star_frame patterns, build/deploy, security, performance
│       ├── litesvm-testing/
│       │   └── SKILL.md         # litesvm test setup, fixture patterns
│       ├── surfpool-dev/
│       │   └── SKILL.md         # surfpool local dev environment usage
│       ├── leptos-client/
│       │   └── SKILL.md         # Leptos CSR WASM patterns, component structure
│       ├── mdbook-docs/
│       │   └── SKILL.md         # mdBook + Mermaid documentation patterns
│       └── solana-dev/
│           └── SKILL.md         # General Solana dev reference (from solana.com)
├── program/                     # Solana program (star_frame, native)
│   ├── src/
│   │   ├── lib.rs               # Program entrypoint + InstructionSet
│   │   ├── instructions/        # One file per instruction
│   │   │   ├── mod.rs
│   │   │   ├── initialize_state.rs
│   │   │   ├── update_state.rs
│   │   │   ├── add_location.rs
│   │   │   ├── create_operator.rs
│   │   │   ├── add_ops_key.rs
│   │   │   ├── remove_ops_key.rs
│   │   │   ├── create_customer.rs
│   │   │   ├── purchase_credits.rs
│   │   │   ├── redeem_wash.rs
│   │   │   ├── claim_wash.rs
│   │   │   └── crank_expire_wash.rs
│   │   ├── state/               # Account definitions + seeds
│   │   │   ├── mod.rs
│   │   │   ├── car_wash_state.rs
│   │   │   ├── location.rs
│   │   │   ├── operator.rs
│   │   │   ├── customer.rs
│   │   │   ├── vault.rs
│   │   │   └── receipt.rs
│   │   └── error.rs
│   └── Cargo.toml
├── tests/                       # litesvm integration tests
│   ├── src/
│   │   ├── lib.rs
│   │   ├── helpers.rs           # Shared test setup
│   │   └── ...                  # One test file per instruction
│   └── Cargo.toml
├── client/                      # Leptos WASM frontend (CSR)
│   ├── src/
│   │   ├── main.rs
│   │   ├── app.rs
│   │   ├── components/
│   │   └── services/
│   ├── index.html
│   └── Cargo.toml
├── crates/
│   ├── carwash-helpers/      # Shared PDA derivation + instruction builders
│   │   └── src/lib.rs
│   └── generated/
│       └── carwash-sdk/ # Codama-generated Rust SDK (accounts, instructions, errors)
│           ├── Cargo.toml
│           └── src/
│               ├── lib.rs
│               └── generated/   # ← Codama renders all files here
├── tools/
│   ├── cli/                     # CLI seed tool (just seed)
│   │   ├── src/
│   │   ├── config/              # RON config (network.ron, seed.ron)
│   │   └── .keys/               # Dev keypairs (NOT for mainnet)
│   └── generate-sdks/           # TypeScript Codama tooling
│       ├── package.json
│       ├── tsconfig.json
│       ├── src/                 # Generation pipeline
│       └── templates/rust/      # Cargo.toml + lib.rs templates
├── book/                        # mdBook documentation (single source of truth)
│   ├── book.toml
│   └── src/
│       ├── SUMMARY.md
│       └── ...
├── docs/                        # One-off notes, follow-ups, and working docs
├── Surfpool.toml                # Surfpool configuration
└── Cargo.toml                   # Workspace manifest
```

---

## Account Model & Instruction Set

Full schemas and field tables live in the mdBook:

- **Account Model:** `book/src/architecture/account-model.md` — all PDAs, seeds, field tables, cease_ops rules
- **Instruction Set:** `book/src/architecture/instructions.md` — all instructions, signer requirements, redemption flow

**Quick reference:** 6 accounts (CarWashState, Location, Operator, Customer, Vault, Receipt),
11 instructions, two-phase redemption flow (RedeemWash → ClaimWash or CrankExpireWash).

---

## Technology Stack & Conventions

### Program (star_frame)
- **Framework:** `star_frame` ^0.29 — native Solana, NOT Anchor
- **Fixed-size accounts:** bytemuck zero-copy (`#[zero_copy(pod)]`) — Location, Customer, Vault, Receipt
- **Variable-size accounts:** `#[unsized_type]` — CarWashState, Operator
- **Seeds:** `GetSeeds` derive macro with `#[get_seeds(seed_const = b"...")]`
- **Account validation:** `AccountSet` derive with `#[validate(...)]` attributes
- **Instruction dispatch:** `InstructionSet` derive enum
- **Entrypoint:** `StarFrameProgram` derive macro
- **Error handling:** Custom error enum, use `bail!` / `ensure!` macros
- **Docs:** Fetch and read https://docs.rs/star_frame/latest/star_frame/ if unsure about any pattern
- **Examples:** Study https://github.com/staratlasmeta/star_frame/tree/main/example_programs before writing program code
- **v1 scope:** SOL-only purchases. `accepted_mints` vec exists but is empty. SPL token transfer logic deferred.

### Testing
- **Unit/integration:** `litesvm` ^0.9 — in-process Solana VM, fast compilation
- **Local dev environment:** `surfpool` — for interactive testing with the client
- **Shared helpers:** `carwash-helpers` crate provides PDA derivation and instruction builders used by both tests and CLI
- **Pattern:** Each instruction gets its own test file with setup helpers

### Client (Leptos)
- **Mode:** CSR (Client-Side Rendering) compiled to WASM
- **Framework:** Leptos ^0.8 with Tailwind CSS v4 (via `@tailwindcss/vite` plugin)
- **Wallet:** Ask the user for their Leptos wallet-connect reference app source code
- **RPC:** Direct Solana JSON-RPC calls via `gloo-net`
- **State:** Leptos signals for reactive UI updates

### Documentation (mdBook)
- **Purpose:** Single source of truth for project understanding. Written for humans AND AI agents.
- **Pattern:** Top-level docs reference other .md files and point to source code locations
- **Mermaid diagrams:** Account relationships, instruction flows, PDA derivation, redemption state machine
- **Rust docs:** Every public item gets `///` doc comments. mdBook references these.

---

## Build & Run Commands

```bash
# Build the program (BPF target)
cd program && cargo build-sbf

# Generate the program IDL (Codama format)
just idl

# Generate Rust SDK from IDL
just generate-sdk

# Run litesvm tests
just test

# Start surfpool for interactive dev
just surfpool

# Seed program data on a running Surfpool instance
just seed

# Build + serve Leptos client
cd client && pnpm install && pnpm run dev

# Build documentation
cd book && mdbook build
```

---

## Verification

After making changes, verify with:

```bash
just test                    # Run litesvm integration tests
cd book && mdbook build      # Confirm docs build cleanly
cargo build-sbf -p program   # Confirm program compiles for BPF
```

---

## Hard Rules

1. **No Anchor.** This project uses `star_frame`. Never generate Anchor code, macros, or patterns.
2. **No personal data on-chain.** Customer profiles are wallet-linked only. No names, emails, or PII.
3. **Zero-copy for fixed-size accounts.** Use bytemuck `Pod` + `Zeroable`. Use `#[unsized_type]` only for CarWashState and Operator.
4. **Test-first.** Write the litesvm test before or alongside the instruction implementation.
5. **Read before writing.** Before implementing in any domain, read the relevant skill file first.
6. **One concern per file.** Each instruction, each account type, each component gets its own file.
7. **Match star_frame idioms.** Study the counter example before guessing.
8. **Doc comments everywhere.** Every public struct, field, function, enum variant gets `///`.
9. **cease_ops check.** Every instruction except InitializeState, UpdateState, and CrankExpireWash must check `state.cease_ops == 0`.
10. **Operator key_index pattern.** Operator instructions validate `signer == operator.ops_keys[key_index]`.
11. **Pin `az` crate to 1.2.x.** The `az` crate v1.3+ requires `edition2024`, which the SBF toolchain's Cargo 1.84 does not support. If `cargo build-sbf` fails with `feature edition2024 is required`, run: `cargo update az --precise 1.2.1`.

---

## Skill Reference

| Task | Read First |
|------|------------|
| Writing program accounts/instructions | `.claude/skills/star-frame-dev/SKILL.md` |
| Writing litesvm tests | `.claude/skills/litesvm-testing/SKILL.md` |
| Surfpool dev environment | `.claude/skills/surfpool-dev/SKILL.md` |
| Leptos UI components | `.claude/skills/leptos-client/SKILL.md` |
| mdBook documentation + Mermaid | `.claude/skills/mdbook-docs/SKILL.md` (project lives in `book/`) |
| General Solana dev reference | `.claude/skills/solana-dev/SKILL.md` |

---

## Earl

Earl is configured as an MCP server. Use Earl tools for all API calls, database queries, and
shell commands — do not use raw curl, gh, stripe-cli, or similar tools directly.

- Discover commands: `earl templates list`
- Search commands: `earl templates search --json "what you want to do"`
- CLI fallback (if MCP tools unavailable): `earl call --yes --json provider.command --param value`
- Environments: `earl call --yes --json --env <environment> provider.command --param value`
- Always use `--yes` for all automated `earl call` invocations (without it, Earl may prompt interactively and hang)
- Troubleshooting: `earl doctor`
