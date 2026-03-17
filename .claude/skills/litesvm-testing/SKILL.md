---
name: litesvm-testing
description: >
  Write and run Solana program tests using the litesvm in-process VM.
  Use when creating test files, writing test helpers, setting up test fixtures,
  or debugging test failures. Triggers: "test", "litesvm", "assert", "fixture".
---

# LiteSVM Testing Patterns

## Overview

litesvm is a fast, lightweight Solana VM that runs in-process. No validator spin-up.
Docs: https://docs.rs/litesvm/latest/litesvm/

## Test Setup Pattern

```rust
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_message::Message;
use solana_transaction::Transaction;

fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();

    // Load the compiled program
    let program_id = carwash_program_id();
    let program_bytes = include_bytes!("../../program/target/deploy/carwash.so");
    svm.add_program(program_id, program_bytes);

    // Create and fund a payer
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap(); // 10 SOL

    (svm, payer)
}

fn carwash_program_id() -> Pubkey {
    // Use the same program ID as in lib.rs
    solana_pubkey::pubkey!("YOUR_PROGRAM_ID_HERE")
}
```

## Building and Sending Transactions

```rust
fn send_instruction(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: solana_instruction::Instruction,
) -> Result<(), Box<dyn std::error::Error>> {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new(&[instruction], Some(&payer.pubkey()));
    let tx = Transaction::new(&[payer], msg, blockhash);
    svm.send_transaction(tx)?;
    Ok(())
}
```

## PDA Derivation in Tests

```rust
fn derive_customer_pda(authority: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"customer", authority.as_ref()],
        program_id,
    )
}

fn derive_vault_pda(customer: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"vault", customer.as_ref()],
        program_id,
    )
}

fn derive_config_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"config"],
        program_id,
    )
}
```

## Building Instructions (Client-Side)

Since we're not using Anchor, build instructions manually with Borsh serialization for data and explicit account metas:

```rust
use solana_instruction::{AccountMeta, Instruction};
use borsh::BorshSerialize;

fn build_create_customer_ix(
    program_id: &Pubkey,
    authority: &Pubkey,
) -> Instruction {
    let (customer_pda, _) = derive_customer_pda(authority, program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, program_id);

    // star_frame uses Anchor-compatible sighash by default
    // sighash = first 8 bytes of SHA256("global:create_customer")
    let discriminator = star_frame::sighash!("global:create_customer");

    Instruction {
        program_id: *program_id,
        accounts: vec![
            AccountMeta::new(*authority, true),          // authority (signer, writable)
            AccountMeta::new(customer_pda, false),       // customer (writable, not signer)
            AccountMeta::new(vault_pda, false),          // vault (writable, not signer)
            AccountMeta::new_readonly(solana_pubkey::pubkey!("11111111111111111111111111111111"), false), // system_program
        ],
        data: discriminator.to_vec(),
    }
}
```

## Test Structure

Each instruction gets its own test file. Follow this pattern:

```rust
// tests/src/test_create_customer.rs

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::*;

    #[test]
    fn test_create_customer_success() {
        let (mut svm, payer) = setup();
        let program_id = carwash_program_id();

        // First initialize config (prerequisite)
        // ... setup config ...

        // Create customer
        let ix = build_create_customer_ix(&program_id, &payer.pubkey());
        send_instruction(&mut svm, &payer, ix).unwrap();

        // Verify customer account exists and has correct data
        let (customer_pda, _) = derive_customer_pda(&payer.pubkey(), &program_id);
        let account = svm.get_account(&customer_pda).unwrap();
        assert_eq!(account.owner, program_id);
        // Deserialize and check fields...
    }

    #[test]
    fn test_create_customer_already_exists() {
        let (mut svm, payer) = setup();
        let program_id = carwash_program_id();

        // Create once — should succeed
        // Create twice — should fail
    }
}
```

## Reading Account Data in Tests

```rust
use bytemuck;

fn read_account_data<T: bytemuck::Pod>(svm: &LiteSVM, address: &Pubkey) -> T {
    let account = svm.get_account(address).expect("Account not found");
    // Skip the 8-byte discriminator if star_frame adds one
    let data = &account.data[8..8 + std::mem::size_of::<T>()];
    *bytemuck::from_bytes(data)
}
```

**Note:** Verify whether star_frame prepends a discriminator to account data. Check the framework docs or test empirically.

## Time Travel (for timestamp-dependent logic)

```rust
use solana_clock::Clock;

// Set clock to a specific timestamp
let mut clock = Clock::default();
clock.unix_timestamp = 1700000000; // Some future time
svm.set_sysvar::<Clock>(&clock);
```

## Test Checklist

- [ ] Each instruction has a success test
- [ ] Each instruction has at least one failure test (wrong signer, insufficient funds, etc.)
- [ ] Tests use shared helpers from `helpers.rs`
- [ ] PDA derivation in tests matches seed definitions in program
- [ ] Account data is verified after each transaction
- [ ] Build program before running tests: `cd program && cargo build-sbf`
