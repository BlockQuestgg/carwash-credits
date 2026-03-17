# Why Leptos

## Context

The project needs a frontend client for interacting with the Solana program. The client must connect a wallet, build transactions, and display account state.

## Options Considered

- **React / Next.js** — Industry standard for Solana dApps. Mature wallet adapter ecosystem (`@solana/wallet-adapter`).
- **Yew** — Rust WASM framework. Older, component-based (similar to React class components).
- **Leptos** — Rust WASM framework with fine-grained reactivity. CSR and SSR modes. Active development.

## Decision

Leptos was chosen to maintain a full Rust stack across every layer of the project.

## Tradeoffs

**What was gained:**

- **Single language** — Program, client, tests, and documentation tooling are all Rust. One toolchain, one dependency manager, shared types between program and client.
- **WASM performance** — Leptos compiles to WebAssembly with fine-grained reactivity (no virtual DOM). Small bundle size and fast execution.
- **Type safety** — Account structures defined in the program crate can be shared with the client. No manual TypeScript type definitions that drift from the source.
- **Portfolio signal** — Demonstrates comfort with Rust beyond the blockchain layer. Shows willingness to use the right tool even when it's unconventional.

**What was sacrificed:**

- **Wallet adapter maturity** — The JavaScript Solana wallet adapter ecosystem is battle-tested. Leptos requires building wallet integration from scratch or adapting JS interop.
- **Community resources** — Far fewer Leptos + Solana examples exist compared to React + Anchor.
- **Hiring pool** — Most frontend Solana developers work in TypeScript/React. A Leptos frontend is harder for teams to maintain without Rust experience.

## Build Tooling: Vite + wasm-pack over Trunk

The client originally used [Trunk](https://trunkrs.dev/) to compile and serve the Leptos WASM app. Trunk is Rust-native and simple — a single `trunk serve` handles compilation, asset bundling, and dev serving. However, it operates in a pure-Rust bubble with no access to the npm ecosystem.

### Why the switch matters

Solana wallet adapters (`@solana/wallet-adapter`) are JavaScript libraries. Connecting to Phantom, Solflare, or any production wallet requires importing and initializing these packages. Trunk has no `node_modules` or bundler pipeline — the only option is inline `<script>` tags and manual JS interop, which doesn't scale past a mock stub.

Switching to [wasm-pack](https://rustwasm.github.io/wasm-pack/) + [Vite](https://vite.dev/) gives us:

- **npm ecosystem access** — `pnpm add @solana/wallet-adapter-wallets` just works. Real wallet integration becomes a TypeScript import instead of a hand-rolled JS bridge.
- **Standard toolchain** — wasm-pack is the official Rust → WASM compiler. Vite is the dominant JS bundler. Both are well-documented and widely adopted.
- **Fast dev server** — Vite serves with instant HMR for CSS/JS changes. Rust changes still require a `build:wasm` re-run (same as Trunk).
- **TypeScript entrypoint** — The JS bootstrap (`js/index.ts`) and wallet bridge (`js/wallet-bridge.ts`) are typed, linted, and bundled by Vite alongside the WASM module.

### What was sacrificed

- **Pure-Rust simplicity** — The project now has a `package.json`, `node_modules/`, and a Vite config. The "no JavaScript" claim no longer holds for the build layer (the Leptos components are still 100% Rust).
- **Single build command** — `trunk serve` was one command. Now it's `pnpm run dev`, which runs `wasm-pack build` then `vite`. The `justfile` abstracts this, but there are more moving parts.

### The tradeoff is worth it

A demo that can only connect a mock wallet isn't a compelling portfolio piece. Real wallet adapter support is the single biggest unlock for making the client useful, and it requires the npm ecosystem. The build complexity is modest and well-contained in `client/package.json` and `client/vite.config.ts`.

## References

- [Leptos documentation](https://leptos.dev/)
- [Leptos GitHub](https://github.com/leptos-rs/leptos)
- [wasm-pack (Rust → WASM compiler)](https://rustwasm.github.io/wasm-pack/)
- [Vite (frontend build tool)](https://vite.dev/)
