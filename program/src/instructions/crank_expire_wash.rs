use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`CrankExpireWash`] instruction.
#[derive(AccountSet)]
pub struct CrankExpireWashAccounts {
    /// Anyone can call this instruction (permissionless crank).
    pub cranker: Signer<SystemAccount>,
    /// The customer's wallet to receive rent refund when receipt closes.
    #[validate(recipient)]
    pub customer_authority: Mut<SystemAccount>,
    /// The Vault PDA (return escrowed credits to balance). Validated in body.
    pub vault: Mut<Account<VaultAccount>>,
    /// The Receipt PDA to expire and close.
    #[cleanup(arg = CloseAccount(()))]
    pub receipt: Mut<Account<ReceiptAccount>>,
}

/// Arguments for the [`CrankExpireWash`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct CrankExpireWash;

/// Expires a pending receipt whose claim window has elapsed.
///
/// Returns escrowed credits to the vault balance and closes the receipt
/// account (rent refunded to the customer's wallet). No cease_ops check --
/// this is a protective instruction that returns customer funds.
#[star_frame_instruction]
fn CrankExpireWash(accounts: &mut CrankExpireWashAccounts, _: (), ctx: &mut Context) -> Result<()> {
    let clock = ctx.get_clock()?;

    let mut receipt = accounts.receipt.data_mut()?;
    ensure!(receipt.status == 0, CarWashError::ReceiptNotPending);
    ensure!(
        receipt.vault == *accounts.vault.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    ensure!(
        clock.unix_timestamp > receipt.expires_at,
        CarWashError::ReceiptNotExpired
    );

    // Mark as expired
    receipt.status = 2; // expired
    drop(receipt);

    // Return escrowed credits to vault balance
    let mut vault = accounts.vault.data_mut()?;
    vault.escrowed = vault
        .escrowed
        .checked_sub(1)
        .ok_or(error!(CarWashError::Overflow))?;
    vault.balance = vault
        .balance
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;

    Ok(())
}
