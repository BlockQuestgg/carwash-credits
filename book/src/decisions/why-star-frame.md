# Why star_frame

## Context

The program needs a framework for building Solana on-chain programs. The framework must support zero-copy account deserialization, PDA derivation, and account validation with minimal runtime overhead.

## Options Considered

- **Anchor** — The most popular Solana framework. Generates IDL, provides account validation macros, large ecosystem.
- **Native (no framework)** — Write raw `process_instruction` with manual account parsing. Maximum control, maximum boilerplate.
- **star_frame** — Native Solana framework built on pinocchio. Provides derive macros for account validation, seeds, and instruction dispatch without IDL generation or runtime overhead.

## Decision

`star_frame` was chosen because it occupies the sweet spot between Anchor's convenience and raw native's control.

## Tradeoffs

**What was gained:**

- **Zero-copy by default** — `#[zero_copy(pod)]` with bytemuck gives direct memory-mapped access to account data. No serialization/deserialization overhead on every instruction.
- **No IDL overhead** — Anchor generates an IDL and includes it in the binary. star_frame doesn't, keeping the program lean.
- **Native Solana patterns** — The code reads like standard Solana program code. No hidden magic or framework-specific abstractions that obscure what the runtime actually does.
- **Flexible validation** — `AccountSet` derive with `#[validate(...)]` attributes provides Anchor-like account validation without Anchor's opinionated account lifecycle.
- **Variable-size accounts** — `#[unsized_type]` with `UnsizedVec` handles accounts like Operator (variable-length keyring) cleanly.

**What was sacrificed:**

- **Ecosystem size** — Anchor has far more tutorials, examples, and community support. star_frame is niche.
- **Client generation** — No auto-generated TypeScript client. A Rust SDK is generated from the program IDL using Codama (`just generate-sdk`), but the Leptos WASM client currently builds transactions manually.
- **Familiarity** — Most Solana developers know Anchor. star_frame requires reading its own documentation.

## References

- [star_frame docs](https://docs.rs/star_frame/latest/star_frame/)
- [star_frame example programs](https://github.com/staratlasmeta/star_frame/tree/main/example_programs)
- [Anchor framework](https://www.anchor-lang.com/) (the alternative not chosen)
