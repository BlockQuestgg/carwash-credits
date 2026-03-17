---
name: star-frame-dev
description: >
  Build and maintain Solana programs using the star_frame framework (pinocchio-based, NOT Anchor).
  Covers account definitions, instruction implementation, PDA seeds, error handling, build/deploy,
  security review, and performance. Use for any on-chain program work.
  Triggers: "program", "instruction", "account", "PDA", "star_frame", "on-chain", "build-sbf", "security review".
---

# star_frame Development Guide

## Before You Start

1. **Docs:** https://docs.rs/star_frame/latest/star_frame/
2. **Examples:** https://github.com/staratlasmeta/star_frame/tree/main/example_programs
3. **Counter example:** https://github.com/staratlasmeta/star_frame/blob/main/example_programs/simple_counter/src/lib.rs
4. **Unsized types:** https://docs.rs/star_frame/latest/star_frame/unsize/index.html
5. **Pinocchio 101:** https://learn.blueshift.gg/en/courses/pinocchio-for-dummies/pinocchio-101
6. **Security checklist:** `.claude/skills/solana-dev/security.md`
7. **CLAUDE.md** account model and instruction set tables

**If the docs or examples don't clarify something, ask the user before guessing. Never fall back to Anchor patterns.**

---

## 1. Program Entrypoint

```rust
use star_frame::prelude::*;

pub mod error;
pub mod instructions;
pub mod state;

use instructions::*;

#[derive(InstructionSet)]
pub enum CarWashInstructionSet {
    InitializeState(InitializeState),
    UpdateState(UpdateState),
    // ... one variant per instruction
}

#[derive(StarFrameProgram)]
#[program(
    instruction_set = CarWashInstructionSet,
    id = "CWash11111111111111111111111111111111111111",
    errors = CarWashError,
)]
pub struct CarWashProgram;
```

---

## 2. Error Handling

Use `#[star_frame_error]` with `#[msg("...")]` per variant. NOT plain derive.

```rust
use star_frame::prelude::*;

#[star_frame_error]
pub enum CarWashError {
    #[msg("Operations are paused")]
    OperationsPaused,
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
}
```

Use `ensure!()` for guards and `bail!()` / `error!()` for explicit errors:
```rust
ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
vault.balance.checked_sub(1).ok_or(error!(CarWashError::Overflow))?;
```

---

## 3. Fixed-Size Accounts (Zero-Copy)

Use for accounts with no variable-length data: Location, Customer, Vault, Receipt.

```rust
use star_frame::prelude::*;

#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"customer")]
pub struct CustomerSeeds {
    pub authority: Pubkey,
}

#[zero_copy(pod)]
#[derive(Default, Debug, Eq, PartialEq, ProgramAccount)]
#[program_account(seeds = CustomerSeeds)]
pub struct CustomerAccount {
    /// Wallet that owns this profile.
    pub authority: Pubkey,
    /// Lifetime credits purchased.
    pub total_purchased: u64,
    /// Lifetime credits redeemed (claimed only).
    pub total_redeemed: u64,
    /// Unix timestamp of account creation.
    pub created_at: i64,
    /// PDA bump seed.
    pub bump: u8,
}
```

**Pod-safe rules:**
- `u8` instead of `bool` (bool is not Pod-safe)
- `[u8; N]` for fixed-length strings
- `i64` for timestamps (matches Solana Clock)
- All fields must be `Copy + Clone + Pod + Zeroable`
- No `Option`, `Vec`, `String`, or `Box`

---

## 4. Variable-Size Accounts (Unsized)

Use for accounts with dynamic collections: CarWashState (`accepted_mints`), Operator (`ops_keys`).

**IMPORTANT:** Use `List<T>`, NOT `UnsizedVec<T>`. star_frame v0.29 uses `List`.

```rust
#[unsized_type(program_account, seeds = CarWashStateSeeds)]
pub struct CarWashStateAccount {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub wash_price_lamports: u64,
    pub cease_ops: u8,
    pub next_location_id: u64,
    #[unsized_start]
    pub accepted_mints: List<Pubkey>,
}
```

**Mutation requires `#[unsized_impl]`:**
```rust
#[unsized_impl]
impl CarWashStateAccount {
    pub fn initialize(&mut self, admin: Pubkey, args: InitializeStateArgs) {
        ***self = CarWashStateAccountSized {
            admin,
            treasury: args.treasury,
            wash_price_lamports: args.wash_price_lamports,
            // ... fixed fields
        };
    }
}
```

**Key rules:**
- `#[unsized_start]` marks where variable-length data begins
- Only ONE unsized field allowed, and it must be last
- Fields before `#[unsized_start]` follow normal Pod rules
- Available containers: `List<T>`, `Map<K, V>`
- Access list fields with `.field_name()` method (generated accessor)
- Mutate with `.data_mut()?` then use `.push()`, `.insert()`, etc.

---

## 5. PDA Seeds

```rust
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"state")]
pub struct CarWashStateSeeds;  // Singleton — no fields

#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"customer")]
pub struct CustomerSeeds {
    pub authority: Pubkey,
}

#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"location")]
pub struct LocationSeeds {
    pub state: Pubkey,
    pub location_id: [u8; 8],  // u64.to_le_bytes()
}

#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"receipt")]
pub struct ReceiptSeeds {
    pub vault: Pubkey,
    pub receipt_id: [u8; 8],  // u64.to_le_bytes()
}
```

**When seeds contain runtime values (e.g., `location_id` from state):** use `#[ix_args(&validate)]` to pass seed bytes through the validation phase.

---

## 6. Account Sets

```rust
#[derive(AccountSet)]
pub struct CreateCustomerAccounts {
    #[validate(funder)]
    pub authority: Signer<Mut<SystemAccount>>,

    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,

    #[validate(arg = (
        Create(()),
        Seeds(CustomerSeeds { authority: *self.authority.pubkey() }),
    ))]
    pub customer: Init<Seeded<Account<CustomerAccount>>>,

    #[validate(arg = (
        Create(()),
        Seeds(VaultSeeds { owner: *self.customer.pubkey() }),
    ))]
    pub vault: Init<Seeded<Account<VaultAccount>>>,

    pub system_program: Program<System>,
}
```

**Account wrapper types:**

| Wrapper | Purpose |
|---------|---------|
| `Signer<...>` | Validates transaction signer |
| `Mut<...>` | Allows writes (omit for read-only) |
| `Init<Seeded<Account<T>>>` | Creates new PDA account |
| `Seeded<Account<T>>` | Validates existing PDA |
| `Account<T>` | Typed program account |
| `SystemAccount` | System-owned account |
| `Program<System>` | System program reference |

**Validation attributes:**

| Attribute | Purpose |
|-----------|---------|
| `#[validate(funder)]` | Marks rent payer for Init accounts |
| `#[validate(arg = Create(()))]` | Creates new account |
| `#[validate(arg = Seeds(...))]` | Validates PDA seeds |
| `#[cleanup(arg = NormalizeRent(()))]` | Adjusts rent on unsized account mutation |

---

## 7. Instructions

### Standard instruction (with args)
```rust
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct ClaimWash {
    #[ix_args(&run)]
    pub key_index: u8,
}

#[star_frame_instruction]
fn ClaimWash(accounts: &mut ClaimWashAccounts, key_index: &u8) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    drop(state);

    // ... business logic ...
    Ok(())
}
```

### No-arg instruction
```rust
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct CrankExpireWash;

#[star_frame_instruction]
fn CrankExpireWash(accounts: &mut CrankExpireWashAccounts, _: ()) -> Result<()> {
    // No-arg instructions receive `_: ()` as the args param
    Ok(())
}
```

### Instruction with validate-phase args (dynamic PDA seeds)
When AccountSet needs runtime values for Seeds validation:

```rust
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct AddLocation {
    #[ix_args(&run)]
    pub name: [u8; 32],
    #[ix_args(&validate)]
    pub location_id: [u8; 8],  // Passed to AccountSet validation
}
```

### Clock access
```rust
#[star_frame_instruction]
fn RedeemWash(
    accounts: &mut RedeemWashAccounts,
    receipt_id: &[u8; 8],
    ctx: &Context,  // 3rd param — always available
) -> Result<()> {
    let clock = ctx.get_clock()?;
    let now = clock.unix_timestamp;
    // ...
}
```

---

## 8. SOL Transfers

**Direct lamport manipulation (no CPI):**
```rust
let cost = state.wash_price_lamports
    .checked_mul(quantity)
    .ok_or(error!(CarWashError::Overflow))?;

**accounts.authority.lamports_mut()? -= cost;
**accounts.treasury.lamports_mut()? += cost;
```

**System CPI (when needed):**
```rust
use star_frame::program::system;

System::cpi(
    system::Transfer { lamports: amount },
    system::TransferCpiAccounts { funder: &from, recipient: &to },
    None,
).invoke()?;
```

---

## 9. Build & Deploy

### Build for SBF target
```bash
cd program && cargo build-sbf
```

Output: `target/deploy/carwash.so` (at workspace root)

### Cargo.toml requirements
```toml
[lib]
crate-type = ["cdylib", "lib"]  # cdylib for BPF, lib for tests
```

### Known build-sbf issues

**"edition2024" errors from transitive deps (e.g., `az` crate):**
```bash
# Pin the offending crate to an edition-2021-compatible version
cargo update az@1.3.0 --precise 1.2.1
```

The SBF toolchain bundles Cargo 1.84.0 which doesn't support edition 2024. Check `Cargo.lock` if builds fail unexpectedly.

**Build validation checklist:**
- [ ] `.so` file exists and is >1KB (not a stub)
- [ ] `file target/deploy/program.so` shows "ELF 64-bit LSB"
- [ ] `cargo check --workspace` passes clean

---

## 10. Security Checklist (star_frame specific)

### Account Validation
- [ ] Owner checks: star_frame handles via `Account<T>` typed wrappers
- [ ] Signer checks: `Signer<...>` wrapper validates automatically
- [ ] PDA validation: `Seeded<...>` with `Seeds(...)` validates derivation
- [ ] Discriminator checks: star_frame handles via `ProgramAccount` / `#[unsized_type]`
- [ ] Reinitialization: `Init<...>` prevents re-creating existing accounts

### Manual Checks Still Required
- [ ] `cease_ops` guard on all guarded instructions
- [ ] Operator `key_index` bounds check + signer match
- [ ] Receipt `status` field validation (pending/claimed/expired)
- [ ] Cross-account relationship validation (receipt.vault == vault.pubkey, etc.)
- [ ] Duplicate mutable account check where relevant

### Arithmetic Safety
- [ ] All math uses `checked_add`, `checked_sub`, `checked_mul`
- [ ] Overflow returns proper error, not panic
- [ ] No unchecked casts between integer types

### State Lifecycle
- [ ] Closed accounts return rent to correct recipient
- [ ] CrankExpireWash properly restores escrowed credits before closing receipt

### CPI Safety
- [ ] System program validated via `Program<System>` wrapper
- [ ] No arbitrary program IDs passed to CPIs

---

## 11. Performance Notes

### Compute Budget
- star_frame + pinocchio is significantly more CU-efficient than Anchor
- Zero-copy accounts avoid deserialization overhead
- Use `drop()` on borrowed data when you're done to avoid borrow conflicts

### Binary Size
- `crate-type = ["cdylib", "lib"]` produces optimized BPF binary
- Profile settings in workspace `[profile.release]`:
  ```toml
  overflow-checks = true
  lto = "fat"
  opt-level = 3
  codegen-units = 1
  ```

### Memory
- Pod structs are stack-allocated (4KB limit per function)
- Unsized accounts are heap-allocated (32KB total heap)
- `drop()` data borrows promptly to free resources

---

## 12. Patterns Checklist

- [ ] Fixed-size accounts use `#[zero_copy(pod)]` + `ProgramAccount`
- [ ] Variable-size accounts use `#[unsized_type]` with `List<T>` (NOT `UnsizedVec`)
- [ ] Seeds defined with `GetSeeds` for every account type
- [ ] Errors use `#[star_frame_error]` with `#[msg("...")]`
- [ ] `cease_ops` checked in all guarded instructions
- [ ] Operator instructions validate `key_index`
- [ ] Arithmetic uses `checked_*` methods
- [ ] Every public item has `///` doc comments
- [ ] One file per instruction, one file per account type
- [ ] No Anchor patterns anywhere

---

## References

- **star_frame docs:** https://docs.rs/star_frame/latest/star_frame/
- **star_frame examples:** https://github.com/staratlasmeta/star_frame/tree/main/example_programs
- **Pinocchio 101:** https://learn.blueshift.gg/en/courses/pinocchio-for-dummies/pinocchio-101
- **Pinocchio patterns:** `.claude/skills/solana-dev/programs-pinocchio.md`
- **Security checklist:** `.claude/skills/solana-dev/security.md`
- **Testing patterns:** `.claude/skills/solana-dev/testing.md`
- **Solana resources:** `.claude/skills/solana-dev/resources.md`
