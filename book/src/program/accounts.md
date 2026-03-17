# Accounts

All program state is stored in six account types. Fixed-size accounts use bytemuck zero-copy (`#[zero_copy(pod)]`). Variable-size accounts use `star_frame`'s `#[unsized_type]`.

## CarWashState

**PDA seeds:** `["state"]` | **Layout:** Unsized | **Source:** `program/src/state/car_wash_state.rs`

The singleton global configuration account. Every non-admin instruction references this account.

| Field | Type | Description |
|-------|------|-------------|
| `admin` | `Pubkey` | Master admin wallet — can update this account |
| `admin_operator` | `Pubkey` | Operator PDA that acts as global admin ops keyring |
| `treasury` | `Pubkey` | SOL destination for credit purchases |
| `wash_price_lamports` | `u64` | Price per wash credit in lamports |
| `claim_window_seconds` | `i64` | Seconds operators have to claim a receipt |
| `cease_ops` | `u8` | 1 = all operations paused |
| `next_location_id` | `u64` | Auto-incrementing location counter |
| `accepted_mints` | `UnsizedVec<Pubkey>` | SPL token mints accepted for purchase (v1: empty, SOL only) |

## Location

**PDA seeds:** `["location", state_pda, location_id_bytes]` | **Layout:** Zero-Copy | **Source:** `program/src/state/location.rs`

Represents a physical car wash location.

| Field | Type | Description |
|-------|------|-------------|
| `state` | `Pubkey` | CarWashState this location belongs to |
| `location_id` | `u64` | Unique ID from `state.next_location_id` |
| `name` | `[u8; 32]` | Location name (UTF-8, null-padded) |
| `is_active` | `u8` | 1 = active, 0 = inactive |
| `total_redemptions` | `u64` | Lifetime claimed washes at this location |
| `bump` | `u8` | PDA bump seed |

## Operator

**PDA seeds:** `["operator", location_pda]` | **Layout:** Unsized | **Source:** `program/src/state/operator.rs`

A keyring of authorized operator wallets for a location. One per location.

| Field | Type | Description |
|-------|------|-------------|
| `location` | `Pubkey` | Location this operator set belongs to |
| `admin` | `Pubkey` | Authority who manages this keyring |
| `ops_keys` | `UnsizedVec<Pubkey>` | Authorized operator wallets |

## Customer

**PDA seeds:** `["customer", wallet_pubkey]` | **Layout:** Zero-Copy | **Source:** `program/src/state/customer.rs`

An anonymous profile linked to a wallet. No personal data stored.

| Field | Type | Description |
|-------|------|-------------|
| `authority` | `Pubkey` | Wallet that owns this profile |
| `total_purchased` | `u64` | Lifetime credits purchased |
| `total_redeemed` | `u64` | Lifetime credits redeemed (claimed only) |
| `created_at` | `i64` | Unix timestamp of creation |
| `bump` | `u8` | PDA bump seed |

## Vault

**PDA seeds:** `["vault", customer_pda]` | **Layout:** Zero-Copy | **Source:** `program/src/state/vault.rs`

Holds a customer's wash credit balance.

| Field | Type | Description |
|-------|------|-------------|
| `owner` | `Pubkey` | Customer PDA this vault belongs to |
| `balance` | `u64` | Available (spendable) credits |
| `escrowed` | `u64` | Credits locked in pending receipts |
| `next_receipt_id` | `u64` | Auto-incrementing receipt counter |
| `last_purchase_ts` | `i64` | Timestamp of last purchase |
| `last_redeem_ts` | `i64` | Timestamp of last redemption |
| `bump` | `u8` | PDA bump seed |

## Receipt

**PDA seeds:** `["receipt", vault_pda, receipt_id_bytes]` | **Layout:** Zero-Copy | **Source:** `program/src/state/receipt.rs`

Represents a single wash redemption.

| Field | Type | Description |
|-------|------|-------------|
| `customer` | `Pubkey` | Customer PDA |
| `vault` | `Pubkey` | Vault PDA |
| `location` | `Pubkey` | Location where redemption was initiated |
| `credits_amount` | `u64` | Number of credits in this receipt |
| `status` | `u8` | 0 = pending, 1 = claimed, 2 = expired |
| `created_at` | `i64` | Unix timestamp of creation |
| `expires_at` | `i64` | `created_at + state.claim_window_seconds` |
| `claimed_by` | `Pubkey` | Operator wallet that claimed, or `Pubkey::default()` |
| `receipt_id` | `u64` | Unique per vault |
| `bump` | `u8` | PDA bump seed |
