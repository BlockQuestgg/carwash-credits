use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`ClaimWash`] instruction.
#[derive(AccountSet)]
pub struct ClaimWashAccounts {
    /// The operator wallet claiming the wash.
    pub signer: Signer<SystemAccount>,
    /// The CarWashState PDA (check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Operator PDA (validate signer against ops_keys). Mutable for unsized data access.
    pub operator: Mut<Account<OperatorAccount>>,
    /// The Location PDA (increment total_redemptions). Validated in body.
    pub location: Mut<Account<LocationAccount>>,
    /// The Customer PDA (increment total_redeemed). Validated in body.
    pub customer: Mut<Account<CustomerAccount>>,
    /// The Vault PDA (decrement escrowed). Validated in body.
    pub vault: Mut<Account<VaultAccount>>,
    /// The Receipt PDA to claim. Validated in body.
    pub receipt: Mut<Account<ReceiptAccount>>,
}

/// Arguments for the [`ClaimWash`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct ClaimWash {
    /// Index into the operator's ops_keys list to validate the signer.
    #[ix_args(&run)]
    pub key_index: u8,
}

/// Finalizes a pending wash receipt by an authorized operator.
///
/// Validates the signer against `operator.ops_keys[key_index]`, then
/// marks the receipt as claimed. cease_ops check required.
#[star_frame_instruction]
fn ClaimWash(accounts: &mut ClaimWashAccounts, key_index: &u8) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    drop(state);

    // Cross-account relationship checks
    let receipt_data = accounts.receipt.data()?;
    ensure!(
        receipt_data.vault == *accounts.vault.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    ensure!(
        receipt_data.customer == *accounts.customer.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    ensure!(
        receipt_data.location == *accounts.location.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    drop(receipt_data);

    // Validate operator key (mutable access needed for unsized list accessor)
    let mut operator = accounts.operator.data_mut()?;
    ensure!(
        operator.location == *accounts.location.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    let ops_keys = operator.ops_keys();
    let idx = *key_index as usize;
    ensure!(idx < ops_keys.len(), CarWashError::InvalidKeyIndex);
    ensure!(
        *accounts.signer.pubkey() == ops_keys[idx],
        CarWashError::OperatorKeyMismatch
    );
    drop(operator);

    // Validate receipt is pending
    let mut receipt = accounts.receipt.data_mut()?;
    ensure!(receipt.status == 0, CarWashError::ReceiptNotPending);

    // Claim the receipt
    receipt.status = 1; // claimed
    receipt.claimed_by = *accounts.signer.pubkey();
    drop(receipt);

    // Update vault escrowed
    let mut vault = accounts.vault.data_mut()?;
    vault.escrowed = vault
        .escrowed
        .checked_sub(1)
        .ok_or(error!(CarWashError::Overflow))?;
    drop(vault);

    // Update customer lifetime redeemed
    let mut customer = accounts.customer.data_mut()?;
    customer.total_redeemed = customer
        .total_redeemed
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;
    drop(customer);

    // Update location lifetime redemptions
    let mut location = accounts.location.data_mut()?;
    location.total_redemptions = location
        .total_redemptions
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;

    Ok(())
}
