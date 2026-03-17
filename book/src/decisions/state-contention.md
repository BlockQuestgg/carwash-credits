# State Contention: Singleton CarWashState

## Decision

The program uses a singleton `CarWashState` PDA (seeds: `["state"]`) as the global configuration account. Every non-admin instruction reads this account to check `cease_ops` and access configuration values like `wash_price_lamports` and `claim_window_seconds`.

## Rationale

A single singleton account holds all operational config. The benefits for a demo of this scope:

- **Simplicity:** One account to initialize, one account to update. No config fragmentation.
- **Atomic pause:** Setting `cease_ops = 1` halts all guarded operations in a single transaction.
- **Predictable PDAs:** Every instruction can derive the state PDA from a single constant seed.

## Tradeoff: Write Lock Contention

On Solana, transactions that write to the same account cannot execute in parallel within a single block. Since `CarWashState` is referenced (read-only) by customer-facing instructions (`PurchaseCredits`, `RedeemWash`, `ClaimWash`), this is not a write contention issue for normal operations — read-only references don't conflict.

However, `AddLocation` writes to state (incrementing `next_location_id`), and `UpdateState` writes to state for config changes. These admin operations will serialize against each other but are infrequent.

**In this demo, contention is not a practical concern** because:

1. Admin writes (`AddLocation`, `UpdateState`) are infrequent setup operations
2. Customer-facing instructions only read state, so they parallelize freely
3. The demo targets a single admin managing a handful of locations

## V2 Mitigation Options

If this were a production system at scale, potential mitigations include:

- **Split config into per-concern accounts:** Separate `PricingConfig`, `OperationsConfig`, etc., so writes to pricing don't block operations toggling.
- **Location-scoped config:** Move `wash_price_lamports` to `LocationAccount` so each location can have independent pricing without touching global state.
- **Batch location creation:** Accept multiple locations in a single instruction to reduce state write frequency.
- **Epoch-based config:** Cache config values in per-epoch accounts that are written once and read many times.

## References

- [Solana account model and parallel execution](https://docs.solana.com/developing/programming-model/accounts)
- `program/src/state/car_wash_state.rs` — account definition
- `program/src/instructions/update_state.rs` — admin config updates
