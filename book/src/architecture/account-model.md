# Account Model

The program uses six account types organized in a hierarchical ownership model. A singleton config account (`CarWashState`) sits at the root, with locations, operators, customers, vaults, and receipts branching off below.

## Entity Relationships

```mermaid
erDiagram
    CAR_WASH_STATE ||--o{ LOCATION : "manages"
    LOCATION ||--|| OPERATOR : "has"
    WALLET ||--|| CUSTOMER : "creates"
    CUSTOMER ||--|| VAULT : "owns"
    VAULT ||--o{ RECEIPT : "contains"
    RECEIPT }o--|| LOCATION : "redeems at"

    CAR_WASH_STATE {
        pubkey admin
        pubkey admin_operator
        pubkey treasury
        u64 wash_price_lamports
        i64 claim_window_seconds
        u8 cease_ops
        u64 next_location_id
    }

    LOCATION {
        pubkey state
        u64 location_id
        bytes32 name
        u8 is_active
        u64 total_redemptions
    }

    OPERATOR {
        pubkey location
        pubkey admin
        vec_pubkey ops_keys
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
        u64 escrowed
        u64 next_receipt_id
        i64 last_purchase_ts
        i64 last_redeem_ts
    }

    RECEIPT {
        pubkey customer
        pubkey vault
        pubkey location
        u64 credits_amount
        u8 status
        i64 created_at
        i64 expires_at
        pubkey claimed_by
        u64 receipt_id
    }
```

## Account Types

### CarWashState (Unsized)

The singleton global config account. Every non-admin instruction must reference this account. Uses `#[unsized_type]` because it contains a variable-length `accepted_mints` vector.

- **PDA seeds:** `["state"]`
- **Source:** `program/src/state/car_wash_state.rs`

### Location (Zero-Copy)

Represents a physical car wash location. Created by the admin, referenced during wash redemptions.

- **PDA seeds:** `["location", state_pda, location_id_bytes]`
- **Source:** `program/src/state/location.rs`

### Operator (Unsized)

A keyring of authorized operator wallets for a location. Uses `#[unsized_type]` because `ops_keys` is a variable-length vector. Operators claim pending wash receipts.

- **PDA seeds:** `["operator", location_pda]`
- **Source:** `program/src/state/operator.rs`

### Customer (Zero-Copy)

An anonymous on-chain profile linked to a wallet. No personal data stored — only aggregate counters.

- **PDA seeds:** `["customer", wallet_pubkey]`
- **Source:** `program/src/state/customer.rs`

### Vault (Zero-Copy)

Holds a customer's wash credit balance. Tracks available credits and credits locked in pending receipts (escrowed).

- **PDA seeds:** `["vault", customer_pda]`
- **Source:** `program/src/state/vault.rs`

### Receipt (Zero-Copy)

Represents a single wash redemption in one of three states: pending, claimed, or expired. Created during `RedeemWash`, finalized by `ClaimWash` or `CrankExpireWash`.

- **PDA seeds:** `["receipt", vault_pda, receipt_id_bytes]`
- **Source:** `program/src/state/receipt.rs`

## Storage Strategy

| Account | Layout | Reason |
|---------|--------|--------|
| CarWashState | `#[unsized_type]` | Variable-length `accepted_mints` vec |
| Operator | `#[unsized_type]` | Variable-length `ops_keys` vec |
| Location | `#[zero_copy(pod)]` | Fixed-size, bytemuck zero-copy |
| Customer | `#[zero_copy(pod)]` | Fixed-size, bytemuck zero-copy |
| Vault | `#[zero_copy(pod)]` | Fixed-size, bytemuck zero-copy |
| Receipt | `#[zero_copy(pod)]` | Fixed-size, bytemuck zero-copy |
