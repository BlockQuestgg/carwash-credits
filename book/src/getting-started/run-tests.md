# Run Tests

Integration tests use `litesvm`, an in-process Solana VM that runs the program without an external validator.

## Run All Tests

```bash
cd tests && cargo test
```

## What Happens

1. Each test creates a fresh `LiteSVM` instance
2. The compiled program `.so` is loaded into the VM
3. Tests build and send transactions, then assert on account state
4. No network, no external processes — everything runs in-process

## Test Structure

Each instruction has its own test file in `tests/src/`:

| File | Tests |
|------|-------|
| `initialize_state.rs` | State PDA creation |
| `update_state.rs` | Config updates, cease_ops toggle |
| `add_location.rs` | Location + Operator creation |
| `create_operator.rs` | Standalone Operator creation |
| `add_ops_key.rs` | Operator keyring management |
| `remove_ops_key.rs` | Operator key removal |
| `create_customer.rs` | Customer + Vault creation |
| `purchase_credits.rs` | SOL transfer + vault credit |
| `redeem_wash.rs` | Receipt creation + escrow |
| `claim_wash.rs` | Operator claim flow |
| `crank_expire_wash.rs` | Expiration + credit return |

Shared setup helpers live in `tests/src/helpers.rs`.
