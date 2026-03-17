use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`CreateCustomer`] instruction.
#[derive(AccountSet)]
pub struct CreateCustomerAccounts {
    /// The user's wallet. Becomes the customer authority. Funds account creation.
    #[validate(funder)]
    pub authority: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Customer PDA to be created, derived from the user's wallet.
    #[validate(arg = (
        Create(()),
        Seeds(CustomerSeeds { authority: *self.authority.pubkey() }),
    ))]
    pub customer: Init<Seeded<Account<CustomerAccount>>>,
    /// The Vault PDA to be created, derived from the customer PDA.
    #[validate(arg = (
        Create(()),
        Seeds(VaultSeeds { owner: *self.customer.pubkey() }),
    ))]
    pub vault: Init<Seeded<Account<VaultAccount>>>,
    /// The Solana system program.
    pub system_program: Program<System>,
}

/// Arguments for the [`CreateCustomer`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct CreateCustomer;

/// Creates a Customer PDA and its associated Vault PDA.
///
/// Each wallet can create exactly one customer profile. The vault starts
/// with zero balance. cease_ops check required.
#[star_frame_instruction]
fn CreateCustomer(accounts: &mut CreateCustomerAccounts, _: (), ctx: &mut Context) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    drop(state);

    let clock = ctx.get_clock()?;

    **accounts.customer.data_mut()? = CustomerAccount {
        authority: *accounts.authority.pubkey(),
        total_purchased: 0,
        total_redeemed: 0,
        created_at: clock.unix_timestamp,
        bump: accounts.customer.access_seeds().bump,
    };

    **accounts.vault.data_mut()? = VaultAccount {
        owner: *accounts.customer.pubkey(),
        balance: 0,
        escrowed: 0,
        next_receipt_id: 0,
        last_purchase_ts: 0,
        last_redeem_ts: 0,
        bump: accounts.vault.access_seeds().bump,
    };

    Ok(())
}
