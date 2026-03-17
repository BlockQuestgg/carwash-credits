//! Shared helpers for the Car Wash Credits Solana program.
//!
//! Contains PDA derivation, instruction builders, and sighash computation
//! used by both the litesvm test suite and the CLI seed tool.

use borsh::BorshSerialize;
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

// ---------------------------------------------------------------------------
// Program IDs
// ---------------------------------------------------------------------------

/// The program ID matching the one declared in program/src/lib.rs.
pub fn carwash_program_id() -> Pubkey {
    solana_pubkey::pubkey!("CWash11111111111111111111111111111111111111")
}

/// System program ID.
pub fn system_program_id() -> Pubkey {
    solana_pubkey::pubkey!("11111111111111111111111111111111")
}

// ---------------------------------------------------------------------------
// PDA derivation helpers
// ---------------------------------------------------------------------------

/// Derives the CarWashState PDA: `["state"]`.
pub fn derive_state_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"state"], program_id)
}

/// Derives a Location PDA: `["location", state, location_id_le_bytes]`.
pub fn derive_location_pda(state: &Pubkey, location_id: u64, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"location", state.as_ref(), &location_id.to_le_bytes()],
        program_id,
    )
}

/// Derives an Operator PDA: `["operator", location]`.
pub fn derive_operator_pda(location: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"operator", location.as_ref()], program_id)
}

/// Derives a Customer PDA: `["customer", authority]`.
pub fn derive_customer_pda(authority: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"customer", authority.as_ref()], program_id)
}

/// Derives a Vault PDA: `["vault", customer]`.
pub fn derive_vault_pda(customer: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"vault", customer.as_ref()], program_id)
}

/// Derives a Receipt PDA: `["receipt", vault, receipt_id_le_bytes]`.
pub fn derive_receipt_pda(vault: &Pubkey, receipt_id: u64, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"receipt", vault.as_ref(), &receipt_id.to_le_bytes()],
        program_id,
    )
}

// ---------------------------------------------------------------------------
// star_frame sighash discriminator
// ---------------------------------------------------------------------------

/// Computes the 8-byte sighash discriminator for a star_frame instruction.
///
/// star_frame uses SHA-256 of `"global:<instruction_name>"` and takes the first 8 bytes.
pub fn sighash(name: &str) -> [u8; 8] {
    use sha2::{Digest, Sha256};

    let hash = Sha256::digest(format!("global:{}", name).as_bytes());
    let mut disc = [0u8; 8];
    disc.copy_from_slice(&hash[..8]);
    disc
}

// ---------------------------------------------------------------------------
// Instruction builder helpers
// ---------------------------------------------------------------------------

/// Builds an InitializeState instruction.
pub fn build_initialize_state_ix(
    admin: &Pubkey,
    treasury: &Pubkey,
    wash_price_lamports: u64,
    claim_window_seconds: i64,
) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("initialize_state");
    let mut data = disc.to_vec();
    treasury.serialize(&mut data).unwrap();
    wash_price_lamports.serialize(&mut data).unwrap();
    claim_window_seconds.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),     // admin (signer, writable)
            AccountMeta::new(state_pda, false), // state
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds an UpdateState instruction.
pub fn build_update_state_ix(
    admin: &Pubkey,
    treasury: Option<Pubkey>,
    wash_price_lamports: Option<u64>,
    claim_window_seconds: Option<i64>,
    cease_ops: Option<u8>,
) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("update_state");
    let mut data = disc.to_vec();
    treasury.serialize(&mut data).unwrap();
    wash_price_lamports.serialize(&mut data).unwrap();
    claim_window_seconds.serialize(&mut data).unwrap();
    cease_ops.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),                        // admin
            AccountMeta::new(state_pda, false),                    // state
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds an AddLocation instruction.
pub fn build_add_location_ix(admin: &Pubkey, location_id: u64, name: [u8; 32]) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (location_pda, _) = derive_location_pda(&state_pda, location_id, &program_id);
    let (operator_pda, _) = derive_operator_pda(&location_pda, &program_id);

    let disc = sighash("add_location");
    let mut data = disc.to_vec();
    name.serialize(&mut data).unwrap();
    location_id.to_le_bytes().serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),                        // admin
            AccountMeta::new(state_pda, false),                    // state
            AccountMeta::new(location_pda, false),                 // location
            AccountMeta::new(operator_pda, false),                 // operator
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a CreateOperator instruction.
pub fn build_create_operator_ix(admin: &Pubkey, location: &Pubkey) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (operator_pda, _) = derive_operator_pda(location, &program_id);

    let disc = sighash("create_operator");
    let data = disc.to_vec();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),                        // admin
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new_readonly(*location, false),           // location
            AccountMeta::new(operator_pda, false),                 // operator
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds an AddOpsKey instruction.
pub fn build_add_ops_key_ix(admin: &Pubkey, operator: &Pubkey, new_key: &Pubkey) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("add_ops_key");
    let mut data = disc.to_vec();
    new_key.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),                        // admin
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new(*operator, false),                    // operator
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a RemoveOpsKey instruction.
pub fn build_remove_ops_key_ix(admin: &Pubkey, operator: &Pubkey, key_index: u8) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("remove_ops_key");
    let mut data = disc.to_vec();
    key_index.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*admin, true),                        // admin
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new(*operator, false),                    // operator
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a CreateCustomer instruction.
pub fn build_create_customer_ix(authority: &Pubkey) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (customer_pda, _) = derive_customer_pda(authority, &program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);

    let disc = sighash("create_customer");
    let data = disc.to_vec();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*authority, true),                    // authority
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new(customer_pda, false),                 // customer
            AccountMeta::new(vault_pda, false),                    // vault
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a PurchaseCredits instruction.
pub fn build_purchase_credits_ix(
    authority: &Pubkey,
    treasury: &Pubkey,
    quantity: u64,
) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (customer_pda, _) = derive_customer_pda(authority, &program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);

    let disc = sighash("purchase_credits");
    let mut data = disc.to_vec();
    quantity.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*authority, true),                    // authority
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new(*treasury, false),                    // treasury
            AccountMeta::new(customer_pda, false),                 // customer
            AccountMeta::new(vault_pda, false),                    // vault
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a RedeemWash instruction.
pub fn build_redeem_wash_ix(authority: &Pubkey, location: &Pubkey, receipt_id: u64) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (customer_pda, _) = derive_customer_pda(authority, &program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);
    let (receipt_pda, _) = derive_receipt_pda(&vault_pda, receipt_id, &program_id);

    let disc = sighash("redeem_wash");
    let mut data = disc.to_vec();
    receipt_id.to_le_bytes().serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(*authority, true),                    // authority
            AccountMeta::new_readonly(state_pda, false),           // state
            AccountMeta::new_readonly(customer_pda, false),        // customer
            AccountMeta::new(vault_pda, false),                    // vault
            AccountMeta::new_readonly(*location, false),           // location
            AccountMeta::new(receipt_pda, false),                  // receipt
            AccountMeta::new_readonly(system_program_id(), false), // system_program
        ],
        data,
    }
}

/// Builds a ClaimWash instruction.
pub fn build_claim_wash_ix(
    operator_signer: &Pubkey,
    operator_pda: &Pubkey,
    location: &Pubkey,
    customer: &Pubkey,
    vault: &Pubkey,
    receipt: &Pubkey,
    key_index: u8,
) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("claim_wash");
    let mut data = disc.to_vec();
    key_index.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(*operator_signer, true), // signer
            AccountMeta::new_readonly(state_pda, false),       // state
            AccountMeta::new(*operator_pda, false),            // operator
            AccountMeta::new(*location, false),                // location
            AccountMeta::new(*customer, false),                // customer
            AccountMeta::new(*vault, false),                   // vault
            AccountMeta::new(*receipt, false),                 // receipt
        ],
        data,
    }
}

/// Builds a ToggleLocationActive instruction.
pub fn build_toggle_location_active_ix(
    admin: &Pubkey,
    location: &Pubkey,
    is_active: u8,
) -> Instruction {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);

    let disc = sighash("toggle_location_active");
    let mut data = disc.to_vec();
    is_active.serialize(&mut data).unwrap();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(*admin, true),     // admin
            AccountMeta::new_readonly(state_pda, false), // state
            AccountMeta::new(*location, false),          // location
        ],
        data,
    }
}

/// Builds a CrankExpireWash instruction.
pub fn build_crank_expire_wash_ix(
    cranker: &Pubkey,
    customer_authority: &Pubkey,
    vault: &Pubkey,
    receipt: &Pubkey,
) -> Instruction {
    let program_id = carwash_program_id();

    let disc = sighash("crank_expire_wash");
    let data = disc.to_vec();

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(*cranker, true),    // cranker
            AccountMeta::new(*customer_authority, false), // customer_authority
            AccountMeta::new(*vault, false),              // vault
            AccountMeta::new(*receipt, false),            // receipt
        ],
        data,
    }
}

// ---------------------------------------------------------------------------
// Utility helpers
// ---------------------------------------------------------------------------

/// Convenience: creates a 32-byte location name from a `&str` (null-padded).
pub fn location_name(s: &str) -> [u8; 32] {
    let mut name = [0u8; 32];
    let bytes = s.as_bytes();
    let len = bytes.len().min(32);
    name[..len].copy_from_slice(&bytes[..len]);
    name
}
