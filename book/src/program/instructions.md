# Instructions

The program exposes 11 instructions. Each is implemented in its own file under `program/src/instructions/`.

## Summary

| Instruction | Signer | cease_ops Check | Description |
|---|---|---|---|
| `InitializeState` | Admin | No | Create the global state PDA |
| `UpdateState` | Admin | No | Update config, toggle cease_ops, manage accepted_mints |
| `AddLocation` | Admin | Yes | Create Location PDA + Operator PDA |
| `CreateOperator` | Admin | Yes | Create Operator PDA for a location |
| `AddOpsKey` | Admin | Yes | Add a wallet to an Operator's keyring |
| `RemoveOpsKey` | Admin | Yes | Remove a wallet from an Operator's keyring by index |
| `CreateCustomer` | User | Yes | Create Customer PDA + Vault PDA |
| `PurchaseCredits` | User | Yes | Transfer SOL to treasury, increment vault balance |
| `RedeemWash` | User | Yes | Create pending Receipt, move credits to escrow |
| `ClaimWash` | Operator | Yes | Finalize a pending Receipt |
| `CrankExpireWash` | Anyone | No | Expire a timed-out Receipt, return credits |

## Admin Instructions

### InitializeState

First instruction after deploy. Creates the singleton `CarWashState` PDA with initial config values.

- **Source:** `program/src/instructions/initialize_state.rs`
- **Signer:** Admin wallet
- **Accounts created:** CarWashState

### UpdateState

Modify global config fields. The admin can change `wash_price_lamports`, `claim_window_seconds`, toggle `cease_ops`, update `treasury`, and manage `accepted_mints`.

- **Source:** `program/src/instructions/update_state.rs`
- **Signer:** Admin wallet (must match `state.admin`)

### AddLocation

Create a new car wash location and its associated Operator PDA. The `location_id` is assigned from `state.next_location_id`, which auto-increments.

- **Source:** `program/src/instructions/add_location.rs`
- **Signer:** Admin wallet
- **Accounts created:** Location, Operator

## Operator Management

### CreateOperator

Create an Operator PDA for a location that doesn't have one yet (standalone creation, separate from `AddLocation`).

- **Source:** `program/src/instructions/create_operator.rs`
- **Signer:** Admin wallet
- **Accounts created:** Operator

### AddOpsKey

Push a wallet public key onto an Operator's `ops_keys` vector, authorizing it to claim washes at that location.

- **Source:** `program/src/instructions/add_ops_key.rs`
- **Signer:** Admin wallet

### RemoveOpsKey

Remove a wallet from an Operator's `ops_keys` by index. This deauthorizes the wallet from claiming washes.

- **Source:** `program/src/instructions/remove_ops_key.rs`
- **Signer:** Admin wallet

## Customer Operations

### CreateCustomer

Create a Customer PDA and its associated Vault PDA. One per wallet.

- **Source:** `program/src/instructions/create_customer.rs`
- **Signer:** User wallet
- **Accounts created:** Customer, Vault

### PurchaseCredits

Transfer SOL from the user's wallet to the treasury and increment the vault's credit balance by the specified quantity. Cost is `wash_price_lamports * quantity`.

- **Source:** `program/src/instructions/purchase_credits.rs`
- **Signer:** User wallet
- **Args:** `quantity: u64`

## Wash Redemption

### RedeemWash

Customer initiates a wash at a location. Creates a pending Receipt, moves 1 credit from `vault.balance` to `vault.escrowed`, and starts the claim window timer.

- **Source:** `program/src/instructions/redeem_wash.rs`
- **Signer:** User wallet

### ClaimWash

Operator finalizes a pending Receipt. Validates the signer against `operator.ops_keys[key_index]`, marks the receipt as claimed, and updates counters on the vault, customer, and location.

- **Source:** `program/src/instructions/claim_wash.rs`
- **Signer:** Operator wallet
- **Args:** `key_index: u8`

### CrankExpireWash

Anyone can call this after the claim window expires. Returns escrowed credits to the vault balance, marks the receipt as expired, and closes the Receipt account (rent returned to the customer wallet).

- **Source:** `program/src/instructions/crank_expire_wash.rs`
- **Signer:** Anyone (permissionless)
