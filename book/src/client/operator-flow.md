# Operator Flow

This page documents the end-to-end journey for an operator using the Car Wash client — from connecting a wallet to selecting a location, viewing pending receipts, and claiming or expiring washes.

## Operator Decision Flow

```mermaid
flowchart TD
    Start([Open App]) --> Role{Select Role}
    Role -->|Operator| Wallet{Wallet Connected?}
    Wallet -->|No| Connect[Connect Wallet]
    Connect --> Wallet
    Wallet -->|Yes| Locations[Fetch Active Locations]
    Locations --> Select[Select Location]
    Select --> Auth{Wallet in ops_keys?}
    Auth -->|No| Denied[Not Authorized - try another location]
    Denied --> Select
    Auth -->|Yes| Pending[View Pending Receipts]

    Pending --> Check{Receipt Status}
    Check -->|Pending + not expired| Claim[Claim Wash]
    Check -->|Pending + expired| Expire[Expire Receipt]
    Check -->|No pending| Wait[Wait for customers]

    Claim --> Pending
    Expire --> Pending
```

## Operator Claim Session

```mermaid
sequenceDiagram
    participant B as Browser
    participant W as Wallet
    participant RPC as Solana RPC
    participant P as Program

    B->>W: Connect wallet
    W-->>B: Public key

    B->>RPC: Fetch active Locations
    RPC-->>B: Location list

    Note over B: Operator selects a location

    B->>RPC: Fetch Operator PDA for location
    RPC-->>B: Operator (ops_keys list)

    B->>B: Check wallet in ops_keys
    Note over B: Authorized at key_index N

    B->>RPC: Fetch pending receipts for location
    RPC-->>B: Pending receipts

    Note over B: Operator claims a receipt
    B->>W: Sign ClaimWash(receipt_id, key_index) tx
    W-->>B: Signed
    B->>RPC: Send transaction
    RPC->>P: ClaimWash
    P-->>RPC: receipt.status = claimed
    RPC-->>B: Confirmed

    B->>RPC: Refresh pending receipts
    RPC-->>B: Updated list (claimed receipt removed)
```

## Selecting a Location

When an operator connects their wallet, the dashboard fetches all active locations from the program. Locations are displayed as a selectable list showing the location name and ID.

The operator selects the location where they are currently working. This determines which pending receipts they will see and which operator keyring is used for authorization.

## Authorization Check

After selecting a location, the dashboard fetches the **Operator PDA** for that location. The Operator account contains an `ops_keys` list — an array of authorized wallet public keys.

The dashboard checks whether the connected wallet appears in `ops_keys`:

- **Authorized** — The wallet's index in `ops_keys` is stored as `key_index` for use in claim transactions. The operator proceeds to view pending receipts.
- **Not authorized** — The dashboard shows a message indicating the wallet is not authorized for this location. The operator can select a different location.

The `key_index` is critical: the `ClaimWash` instruction requires it as an argument so the program can verify `signer == operator.ops_keys[key_index]` on-chain.

## Claiming Pending Receipts

The dashboard fetches all receipts for the selected location with `status == pending` using a `getProgramAccounts` RPC call filtered by the location public key and receipt discriminator.

Each pending receipt is displayed as a card showing:
- Customer vault (truncated public key)
- Credits amount
- Creation time
- Time remaining until expiration

If the receipt has not expired, the operator can click **"Claim Wash"** to send a `ClaimWash` instruction:

1. The program verifies `signer == operator.ops_keys[key_index]`
2. Sets `receipt.status = claimed` and `receipt.claimed_by = signer`
3. Decrements `vault.escrowed` by the receipt's credit amount
4. Increments `customer.total_redeemed` and `location.total_redemptions`

After confirmation, the receipt disappears from the pending list.

## Expiring Overdue Receipts

If a receipt's `expires_at` timestamp has passed and no operator has claimed it, the receipt card shows an **"Expire Receipt"** button instead of (or alongside) the claim button.

Clicking it sends a `CrankExpireWash` instruction. This is a permissionless operation — anyone can call it, not just operators. It is exposed on the operator dashboard as a convenience since operators are likely to notice overdue receipts.

Expiring a receipt:
1. Verifies `clock.unix_timestamp > receipt.expires_at` and `receipt.status == pending`
2. Sets `receipt.status = expired`
3. Returns escrowed credits to the customer's vault balance
4. Closes the receipt account and returns rent to the customer's wallet

This protects customers from losing credits when operators fail to claim within the configured window.
