use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`RedeemWash`] instruction.
#[derive(AccountSet)]
#[validate(arg = &[u8; 8])]
pub struct RedeemWashAccounts {
    /// The user's wallet. Must be the customer's authority. Funds receipt creation.
    #[validate(funder)]
    pub authority: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (read claim_window_seconds, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Customer PDA (verify authority).
    #[validate(arg = Seeds(CustomerSeeds { authority: *self.authority.pubkey() }))]
    pub customer: Seeded<Account<CustomerAccount>>,
    /// The Vault PDA (decrement balance, increment escrowed).
    #[validate(arg = Seeds(VaultSeeds { owner: *self.customer.pubkey() }))]
    pub vault: Mut<Seeded<Account<VaultAccount>>>,
    /// The Location PDA where the wash is being redeemed. Validated in body.
    pub location: Account<LocationAccount>,
    /// The Receipt PDA to be created. Seeds provided from instruction validate arg.
    #[validate(arg = (
        Create(()),
        Seeds(ReceiptSeeds {
            vault: *self.vault.pubkey(),
            receipt_id: *arg,
        }),
    ))]
    pub receipt: Init<Seeded<Account<ReceiptAccount>>>,
    /// The Solana system program.
    pub system_program: Program<System>,
}

/// Arguments for the [`RedeemWash`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct RedeemWash {
    /// The expected receipt ID as le bytes for PDA derivation.
    /// Client reads `vault.next_receipt_id` and converts to `u64::to_le_bytes()`.
    #[ix_args(&validate)]
    pub receipt_id: [u8; 8],
}

/// Initiates a wash redemption at a location by creating a pending Receipt.
///
/// Moves one credit from vault.balance to vault.escrowed and creates a
/// Receipt with status=pending. The operator must claim within the claim
/// window, or anyone can expire it. cease_ops check required.
#[star_frame_instruction]
fn RedeemWash(accounts: &mut RedeemWashAccounts, _: (), ctx: &mut Context) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    let claim_window = state.claim_window_seconds;
    drop(state);

    // Verify location belongs to this state and is active
    let location_data = accounts.location.data()?;
    ensure!(
        location_data.state == *accounts.state.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    ensure!(
        location_data.is_active == 1,
        CarWashError::LocationInactive
    );
    drop(location_data);

    let mut vault = accounts.vault.data_mut()?;
    ensure!(vault.balance >= 1, CarWashError::InsufficientCredits);

    let receipt_id_bytes = accounts.receipt.access_seeds().seeds.receipt_id;
    let receipt_id = u64::from_le_bytes(receipt_id_bytes);
    ensure!(
        receipt_id == vault.next_receipt_id,
        CarWashError::ReceiptIdMismatch
    );

    vault.balance = vault
        .balance
        .checked_sub(1)
        .ok_or(error!(CarWashError::Overflow))?;
    vault.escrowed = vault
        .escrowed
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;
    vault.next_receipt_id = receipt_id
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;

    let clock = ctx.get_clock()?;
    let now = clock.unix_timestamp;
    vault.last_redeem_ts = now;
    drop(vault);

    let expires_at = now
        .checked_add(claim_window)
        .ok_or(error!(CarWashError::Overflow))?;

    **accounts.receipt.data_mut()? = ReceiptAccount {
        customer: *accounts.customer.pubkey(),
        vault: *accounts.vault.pubkey(),
        location: *accounts.location.pubkey(),
        claimed_by: Pubkey::default(),
        credits_amount: 1,
        created_at: now,
        expires_at,
        receipt_id,
        status: 0, // pending
        bump: accounts.receipt.access_seeds().bump,
    };

    Ok(())
}
