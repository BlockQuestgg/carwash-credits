# Customer Flow

This page documents the end-to-end journey for a customer using the Car Wash client — from connecting a wallet to purchasing credits, redeeming washes, and viewing receipts.

## Customer Decision Flow

```mermaid
flowchart TD
    Start([Open App]) --> Role{Select Role}
    Role -->|Customer| Wallet{Wallet Connected?}
    Wallet -->|No| Connect[Connect Wallet]
    Connect --> Wallet
    Wallet -->|Yes| HasProfile{Has Profile?}
    HasProfile -->|No| Create[Create Profile]
    Create --> Dashboard
    HasProfile -->|Yes| Dashboard[Customer Dashboard]

    Dashboard --> Action{Choose Action}
    Action -->|Purchase| Purchase[Purchase Credits]
    Action -->|Redeem| Redeem[Redeem at Location]
    Action -->|View| Receipts[View Receipts]
    Action -->|Reclaim| Expire[Reclaim Expired Credits]

    Purchase --> Dashboard
    Redeem --> Receipts
    Expire --> Dashboard
```

## Full Customer Session

```mermaid
sequenceDiagram
    participant B as Browser
    participant W as Wallet
    participant RPC as Solana RPC
    participant P as Program

    B->>W: Connect wallet
    W-->>B: Public key

    B->>RPC: Fetch CarWashState
    RPC-->>B: State (price, treasury, locations)

    B->>RPC: Fetch Customer PDA
    RPC-->>B: Not found (new user)

    Note over B: User clicks "Create Profile"
    B->>W: Sign CreateCustomer tx
    W-->>B: Signed
    B->>RPC: Send transaction
    RPC->>P: CreateCustomer
    P-->>RPC: Customer + Vault PDAs created
    RPC-->>B: Confirmed

    B->>RPC: Fetch Customer + Vault
    RPC-->>B: balance: 0, escrowed: 0

    Note over B: User purchases 5 credits
    B->>W: Sign PurchaseCredits(qty: 5) tx
    W-->>B: Signed
    B->>RPC: Send transaction
    RPC->>P: PurchaseCredits
    P-->>RPC: SOL → treasury, vault.balance += 5
    RPC-->>B: Confirmed

    B->>RPC: Refresh Vault
    RPC-->>B: balance: 5

    Note over B: User redeems at a location
    B->>W: Sign RedeemWash tx
    W-->>B: Signed
    B->>RPC: Send transaction
    RPC->>P: RedeemWash
    P-->>RPC: balance → escrow, receipt created
    RPC-->>B: Confirmed

    B->>RPC: Fetch receipts
    RPC-->>B: 1 pending receipt
```

## Creating a Profile

When a customer connects their wallet for the first time, they have no on-chain profile. The dashboard detects this and prompts them to create one.

Creating a profile sends a single `CreateCustomer` instruction that initializes two accounts:

- **Customer PDA** — `["customer", wallet_pubkey]` — stores lifetime stats (total purchased, total redeemed, creation timestamp)
- **Vault PDA** — `["vault", customer_pda]` — stores the credit balance, escrowed amount, and receipt counter

After creation, the dashboard refreshes and shows the vault view with a zero balance.

## Purchasing Credits

From the dashboard, customers enter a quantity and click "Buy Credits." The UI shows the total cost calculated from the on-chain `wash_price_lamports`:

```
Total cost = quantity × wash_price_lamports
```

The `PurchaseCredits` instruction:
1. Transfers SOL from the customer's wallet to the treasury via system transfer
2. Increments `vault.balance` by the purchased quantity
3. Increments `customer.total_purchased` by the same amount

After confirmation, the vault view updates to reflect the new balance.

## Redeeming at a Location

The dashboard lists all active locations. Each location has a "Redeem" button (disabled if the vault has no available credits).

Clicking "Redeem" sends a `RedeemWash` instruction that:
1. Decrements `vault.balance` by 1
2. Increments `vault.escrowed` by 1
3. Creates a **Receipt PDA** with `status = pending` and an expiration timestamp (`now + claim_window_seconds`)

The receipt appears in the receipt list with a "Pending" badge and a live countdown timer showing time remaining until expiration.

## Viewing Receipts

The receipt list fetches all receipts for the customer's vault and displays them with status badges:

| Status | Badge | Description |
|--------|-------|-------------|
| Pending | Pending | Waiting for operator to claim. Shows countdown timer. |
| Claimed | Claimed | Operator confirmed the wash. Shows claiming operator. |
| Expired | Expired | Claim window passed. Credits can be reclaimed. |

Pending receipts show a live countdown that ticks every second using `js_sys::Date::now()` for the browser clock.

## Reclaiming Expired Credits

If a receipt's claim window expires without an operator claiming it, the customer (or anyone) can send a `CrankExpireWash` instruction. On the customer dashboard, expired receipts show a "Reclaim Credits" button.

Cranking an expired receipt:
1. Sets `receipt.status = expired`
2. Moves credits back: `vault.escrowed -= 1`, `vault.balance += 1`
3. Closes the receipt account and returns the rent to the customer's wallet

After reclaiming, the credit reappears in the vault balance and the receipt is removed from the list.
