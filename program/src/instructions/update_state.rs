use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`UpdateState`] instruction.
#[derive(AccountSet)]
pub struct UpdateStateAccounts {
    /// The admin wallet (must match `state.admin`).
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA to update.
    #[validate(arg = Seeds(CarWashStateSeeds))]
    #[cleanup(arg = NormalizeRent(()))]
    pub state: Mut<Seeded<Account<CarWashStateAccount>>>,
    /// The Solana system program (needed for rent normalization).
    pub system_program: Program<System>,
}

/// Arguments for the [`UpdateState`] instruction.
///
/// Each field is optional -- only provided fields are updated.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct UpdateState {
    /// Update parameters.
    #[ix_args(run)]
    pub args: UpdateStateArgs,
}

/// Optional fields that can be updated on the program state.
#[derive(BorshSerialize, BorshDeserialize, Debug, Copy, Clone, TypeToIdl)]
pub struct UpdateStateArgs {
    /// New treasury wallet, if changing.
    pub treasury: Option<Pubkey>,
    /// New wash price in lamports, if changing.
    pub wash_price_lamports: Option<u64>,
    /// New claim window in seconds, if changing.
    pub claim_window_seconds: Option<i64>,
    /// New cease_ops flag, if changing.
    pub cease_ops: Option<u8>,
}

/// Updates the global CarWashState configuration.
///
/// Only the admin can call this. No cease_ops check -- the admin
/// must always be able to update state (including un-pausing).
#[star_frame_instruction]
fn UpdateState(accounts: &mut UpdateStateAccounts, args: UpdateStateArgs) -> Result<()> {
    let mut state = accounts.state.data_mut()?;
    ensure!(
        *accounts.admin.pubkey() == state.admin,
        CarWashError::AdminMismatch
    );

    if let Some(treasury) = args.treasury {
        state.treasury = treasury;
    }
    if let Some(price) = args.wash_price_lamports {
        state.wash_price_lamports = price;
    }
    if let Some(window) = args.claim_window_seconds {
        state.claim_window_seconds = window;
    }
    if let Some(ops) = args.cease_ops {
        state.cease_ops = ops;
    }

    Ok(())
}
