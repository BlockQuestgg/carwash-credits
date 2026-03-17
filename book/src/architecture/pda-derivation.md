# PDA Derivation

All program accounts are Program Derived Addresses (PDAs). Each account's address is deterministically derived from a set of seeds, ensuring uniqueness and enabling on-chain verification without storing addresses explicitly.

## Derivation Tree

```mermaid
flowchart TD
    PROG[Program ID] --> STATE

    STATE["CarWashState<br/>seeds: [&quot;state&quot;]"]
    STATE --> LOC["Location<br/>seeds: [&quot;location&quot;, state_pda, location_id_bytes]"]
    LOC --> OP["Operator<br/>seeds: [&quot;operator&quot;, location_pda]"]

    WALLET[Wallet Pubkey] --> CUST["Customer<br/>seeds: [&quot;customer&quot;, wallet_pubkey]"]
    CUST --> VAULT["Vault<br/>seeds: [&quot;vault&quot;, customer_pda]"]
    VAULT --> RCPT["Receipt<br/>seeds: [&quot;receipt&quot;, vault_pda, receipt_id_bytes]"]

    style STATE fill:#1E3A5F,color:#fff
    style LOC fill:#1E3A5F,color:#fff
    style OP fill:#1E3A5F,color:#fff
    style CUST fill:#FFD700,color:#000
    style VAULT fill:#FFD700,color:#000
    style RCPT fill:#FFD700,color:#000
```

**Legend:** Blue = admin-managed accounts. Gold = customer-managed accounts.

## Seed Reference

| Account | Seeds | Derived From |
|---------|-------|--------------|
| CarWashState | `["state"]` | Program ID only |
| Location | `["location", state_pda, location_id.to_le_bytes()]` | State PDA + auto-incrementing ID |
| Operator | `["operator", location_pda]` | Location PDA (one operator per location) |
| Customer | `["customer", wallet_pubkey]` | Wallet public key (one customer per wallet) |
| Vault | `["vault", customer_pda]` | Customer PDA (one vault per customer) |
| Receipt | `["receipt", vault_pda, receipt_id.to_le_bytes()]` | Vault PDA + auto-incrementing ID |

## Design Rationale

**Chained derivation** — Vault is derived from Customer (not wallet), and Receipt from Vault. This creates a natural ownership chain that the program validates on every instruction. If an account's parent doesn't match, the PDA won't resolve.

**Auto-incrementing IDs** — Location IDs come from `state.next_location_id`; Receipt IDs come from `vault.next_receipt_id`. This keeps PDAs unique without requiring callers to generate random seeds.

**One-to-one constraints** — Customer-per-wallet and Operator-per-location are enforced by the seed structure itself. The PDA derivation makes duplicates impossible.
