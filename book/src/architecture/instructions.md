# Instruction Flow

The program exposes 11 instructions grouped into four categories: admin setup, operator management, customer operations, and the two-phase wash redemption flow.

## Instruction Categories

```mermaid
graph LR
    subgraph Admin["Admin Setup"]
        IS[InitializeState]
        US[UpdateState]
        AL[AddLocation]
    end

    subgraph Ops["Operator Management"]
        CO[CreateOperator]
        AK[AddOpsKey]
        RK[RemoveOpsKey]
    end

    subgraph Customer["Customer Operations"]
        CC[CreateCustomer]
        PC[PurchaseCredits]
    end

    subgraph Redeem["Wash Redemption"]
        RW[RedeemWash]
        CW[ClaimWash]
        CE[CrankExpireWash]
    end
```

## Purchase Flow

When a customer purchases wash credits, SOL transfers from their wallet to the treasury, and the vault balance increments.

```mermaid
sequenceDiagram
    participant W as Wallet
    participant P as Program
    participant C as Customer PDA
    participant V as Vault PDA
    participant T as Treasury

    W->>P: PurchaseCredits(quantity)
    P->>P: Verify customer exists
    P->>P: Verify cease_ops == 0
    P->>P: Calculate cost = wash_price_lamports * quantity
    P->>W: Debit SOL (system transfer)
    P->>T: Credit SOL
    P->>V: vault.balance += quantity
    P->>C: customer.total_purchased += quantity
    P-->>W: Success
```

## Two-Phase Wash Redemption

The wash redemption uses a two-phase commit pattern. The customer initiates a redemption, which creates a pending receipt with credits moved to escrow. An operator at the location then claims the receipt, or if nobody claims in time, anyone can crank the expiration to return credits.

### Phase 1: Customer Redeems

```mermaid
sequenceDiagram
    participant CW as Customer Wallet
    participant P as Program
    participant V as Vault PDA
    participant R as Receipt PDA
    participant L as Location PDA

    CW->>P: RedeemWash(location)
    P->>P: Verify location.is_active == 1
    P->>P: Verify vault.balance >= 1
    P->>V: vault.balance -= 1
    P->>V: vault.escrowed += 1
    P->>V: vault.next_receipt_id += 1
    P->>R: Create Receipt (status=pending)
    P->>R: expires_at = now + claim_window_seconds
    P-->>CW: Success
```

### Phase 2a: Operator Claims

```mermaid
sequenceDiagram
    participant OW as Operator Wallet
    participant P as Program
    participant O as Operator PDA
    participant R as Receipt PDA
    participant V as Vault PDA
    participant C as Customer PDA
    participant L as Location PDA

    OW->>P: ClaimWash(receipt_id, key_index)
    P->>O: Verify signer == ops_keys[key_index]
    P->>R: Verify receipt.status == pending
    P->>R: receipt.status = claimed
    P->>R: receipt.claimed_by = signer
    P->>V: vault.escrowed -= 1
    P->>C: customer.total_redeemed += 1
    P->>L: location.total_redemptions += 1
    P-->>OW: Success
```

### Phase 2b: Expiration Crank

```mermaid
sequenceDiagram
    participant Any as Anyone
    participant P as Program
    participant R as Receipt PDA
    participant V as Vault PDA
    participant CW as Customer Wallet

    Any->>P: CrankExpireWash(receipt_id)
    P->>R: Verify clock > receipt.expires_at
    P->>R: Verify receipt.status == pending
    P->>R: receipt.status = expired
    P->>V: vault.escrowed -= 1
    P->>V: vault.balance += 1
    P->>P: Close Receipt account
    P->>CW: Return rent to customer wallet
    P-->>Any: Success
```

## Receipt State Machine

```mermaid
stateDiagram-v2
    [*] --> Pending: RedeemWash
    Pending --> Claimed: ClaimWash (operator)
    Pending --> Expired: CrankExpireWash (anyone, after timeout)
    Claimed --> [*]
    Expired --> [*]
```
