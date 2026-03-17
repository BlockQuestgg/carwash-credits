use star_frame::prelude::*;

use crate::state::*;

/// Accounts required by the [`InitializeState`] instruction.
#[derive(AccountSet)]
pub struct InitializeStateAccounts {
    /// The admin wallet that will own the program state. Also funds account creation.
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA to be created.
    #[validate(arg = (Create(()), Seeds(CarWashStateSeeds)))]
    pub state: Init<Seeded<Account<CarWashStateAccount>>>,
    /// The Solana system program.
    pub system_program: Program<System>,
}

/// Arguments for the [`InitializeState`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct InitializeState {
    /// Combined initialization parameters.
    #[ix_args(run)]
    pub args: InitializeStateArgs,
}

/// Parameters for initializing the program state.
#[derive(BorshSerialize, BorshDeserialize, Debug, Copy, Clone, TypeToIdl)]
pub struct InitializeStateArgs {
    /// The SOL/token destination wallet for wash credit purchases.
    pub treasury: Pubkey,
    /// Price per single wash credit in lamports.
    pub wash_price_lamports: u64,
    /// Seconds operators have to claim a pending receipt.
    pub claim_window_seconds: i64,
}

/// Creates the global CarWashState PDA.
///
/// This is the first instruction called after program deployment. It
/// initializes the singleton state account with admin configuration.
/// No cease_ops check -- this instruction creates the state.
#[star_frame_instruction]
fn InitializeState(
    accounts: &mut InitializeStateAccounts,
    args: InitializeStateArgs,
) -> Result<()> {
    accounts
        .state
        .data_mut()?
        .initialize(*accounts.admin.pubkey(), args);
    Ok(())
}
