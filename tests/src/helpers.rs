pub use carwash_helpers::*;

use litesvm::LiteSVM;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_message::Message;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_transaction::Transaction;

/// Creates a new LiteSVM instance with the program loaded and a funded payer.
///
/// Returns `None` if the program .so file is not available (build-sbf not run).
pub fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let program_id = carwash_program_id();
    let program_bytes = include_bytes!("../../target/deploy/carwash.so");
    svm.add_program(program_id, program_bytes)
        .expect("Failed to load program .so — run `cd program && cargo build-sbf` first");
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer)
}

/// Sends a single instruction signed by the given payer.
pub fn send_ix(
    svm: &mut LiteSVM,
    payer: &Keypair,
    ix: Instruction,
) -> litesvm::types::TransactionResult {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[payer], msg, blockhash);
    svm.send_transaction(tx)
}

/// Sends a single instruction signed by the payer and an additional signer.
pub fn send_ix_with_signer(
    svm: &mut LiteSVM,
    payer: &Keypair,
    signer: &Keypair,
    ix: Instruction,
) -> litesvm::types::TransactionResult {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[payer, signer], msg, blockhash);
    svm.send_transaction(tx)
}

// ---------------------------------------------------------------------------
// Higher-level test setup helpers
// ---------------------------------------------------------------------------

/// Default treasury keypair for tests.
pub fn treasury_keypair() -> Keypair {
    Keypair::new()
}

/// Runs InitializeState with default test values. Returns the treasury pubkey.
pub fn initialize_state(
    svm: &mut LiteSVM,
    admin: &Keypair,
    treasury: &Pubkey,
    wash_price_lamports: u64,
    claim_window_seconds: i64,
) {
    let ix = build_initialize_state_ix(
        &admin.pubkey(),
        treasury,
        wash_price_lamports,
        claim_window_seconds,
    );
    send_ix(svm, admin, ix).unwrap();
}

/// Adds a location and returns (location_pda, operator_pda).
pub fn add_location(
    svm: &mut LiteSVM,
    admin: &Keypair,
    location_id: u64,
    name: &str,
) -> (Pubkey, Pubkey) {
    let program_id = carwash_program_id();
    let (state_pda, _) = derive_state_pda(&program_id);
    let (location_pda, _) = derive_location_pda(&state_pda, location_id, &program_id);
    let (operator_pda, _) = derive_operator_pda(&location_pda, &program_id);

    let ix = build_add_location_ix(&admin.pubkey(), location_id, location_name(name));
    send_ix(svm, admin, ix).unwrap();
    (location_pda, operator_pda)
}

/// Adds an ops key and returns the operator wallet keypair.
pub fn add_ops_key(svm: &mut LiteSVM, admin: &Keypair, operator_pda: &Pubkey, ops_key: &Pubkey) {
    let ix = build_add_ops_key_ix(&admin.pubkey(), operator_pda, ops_key);
    send_ix(svm, admin, ix).unwrap();
}

/// Creates a customer and vault. Returns (customer_pda, vault_pda).
pub fn create_customer(svm: &mut LiteSVM, user: &Keypair) -> (Pubkey, Pubkey) {
    let program_id = carwash_program_id();
    let (customer_pda, _) = derive_customer_pda(&user.pubkey(), &program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);

    let ix = build_create_customer_ix(&user.pubkey());
    send_ix(svm, user, ix).unwrap();
    (customer_pda, vault_pda)
}

/// Purchases credits for a customer.
pub fn purchase_credits(svm: &mut LiteSVM, user: &Keypair, treasury: &Pubkey, quantity: u64) {
    let ix = build_purchase_credits_ix(&user.pubkey(), treasury, quantity);
    send_ix(svm, user, ix).unwrap();
}

/// Redeems a wash. Returns the receipt PDA.
pub fn redeem_wash(
    svm: &mut LiteSVM,
    user: &Keypair,
    location: &Pubkey,
    receipt_id: u64,
) -> Pubkey {
    let program_id = carwash_program_id();
    let (customer_pda, _) = derive_customer_pda(&user.pubkey(), &program_id);
    let (vault_pda, _) = derive_vault_pda(&customer_pda, &program_id);
    let (receipt_pda, _) = derive_receipt_pda(&vault_pda, receipt_id, &program_id);

    let ix = build_redeem_wash_ix(&user.pubkey(), location, receipt_id);
    send_ix(svm, user, ix).unwrap();
    receipt_pda
}
