use star_frame::prelude::*;
use star_frame::program::system;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`PurchaseCredits`] instruction.
#[derive(AccountSet)]
pub struct PurchaseCreditsAccounts {
    /// The user's wallet. Must be the customer's authority. Pays SOL for credits.
    pub authority: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (read wash_price_lamports, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The treasury wallet that receives the SOL payment.
    #[validate(address = &self.state.data().unwrap().treasury)]
    pub treasury: Mut<SystemAccount>,
    /// The Customer PDA (update total_purchased).
    #[validate(arg = Seeds(CustomerSeeds { authority: *self.authority.pubkey() }))]
    pub customer: Mut<Seeded<Account<CustomerAccount>>>,
    /// The Vault PDA (increment balance).
    #[validate(arg = Seeds(VaultSeeds { owner: *self.customer.pubkey() }))]
    pub vault: Mut<Seeded<Account<VaultAccount>>>,
    /// The Solana system program (needed for SOL transfer CPI).
    pub system_program: Program<System>,
}

/// Arguments for the [`PurchaseCredits`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct PurchaseCredits {
    /// Number of wash credits to purchase.
    #[ix_args(&run)]
    pub quantity: u64,
}

/// Purchases wash credits by transferring SOL from the user to the treasury.
///
/// The cost is `state.wash_price_lamports * quantity`. Credits are added
/// to the vault balance. cease_ops check required.
#[star_frame_instruction]
fn PurchaseCredits(
    accounts: &mut PurchaseCreditsAccounts,
    quantity: &u64,
    ctx: &mut Context,
) -> Result<()> {
    let quantity = *quantity;
    ensure!(quantity > 0, CarWashError::InvalidQuantity);

    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);

    let cost = state
        .wash_price_lamports
        .checked_mul(quantity)
        .ok_or(error!(CarWashError::Overflow))?;
    drop(state);

    // Transfer SOL from authority to treasury via System program CPI.
    System::cpi(
        system::Transfer { lamports: cost },
        system::TransferCpiAccounts {
            funder: *accounts.authority.account_info(),
            recipient: *accounts.treasury.account_info(),
        },
        None,
    )
    .invoke()?;

    let clock = ctx.get_clock()?;

    let mut customer = accounts.customer.data_mut()?;
    customer.total_purchased = customer
        .total_purchased
        .checked_add(quantity)
        .ok_or(error!(CarWashError::Overflow))?;
    drop(customer);

    let mut vault = accounts.vault.data_mut()?;
    vault.balance = vault
        .balance
        .checked_add(quantity)
        .ok_or(error!(CarWashError::Overflow))?;
    vault.last_purchase_ts = clock.unix_timestamp;

    Ok(())
}
