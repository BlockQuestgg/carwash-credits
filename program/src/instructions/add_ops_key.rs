use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`AddOpsKey`] instruction.
#[derive(AccountSet)]
pub struct AddOpsKeyAccounts {
    /// The admin wallet. Must match `state.admin`. Funds rent if account grows.
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (verify admin, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Operator PDA to add the key to. Relationship validated in body.
    #[cleanup(arg = NormalizeRent(()))]
    pub operator: Mut<Account<OperatorAccount>>,
    /// The Solana system program (needed for rent normalization).
    pub system_program: Program<System>,
}

/// Arguments for the [`AddOpsKey`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct AddOpsKey {
    /// The operator wallet public key to add.
    #[ix_args(&run)]
    pub new_key: Pubkey,
}

/// Pushes a new operator wallet key to the Operator's ops_keys list.
///
/// Only the admin can add operator keys. cease_ops check required.
#[star_frame_instruction]
fn AddOpsKey(accounts: &mut AddOpsKeyAccounts, new_key: &Pubkey) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    ensure!(
        *accounts.admin.pubkey() == state.admin,
        CarWashError::AdminMismatch
    );
    let admin = state.admin;
    drop(state);

    // Verify operator admin matches state admin
    let operator_data = accounts.operator.data()?;
    ensure!(
        operator_data.admin == admin,
        CarWashError::AccountRelationshipMismatch
    );
    drop(operator_data);

    let mut operator = accounts.operator.data_mut()?;
    let mut ops_keys = operator.ops_keys();
    ops_keys.insert(ops_keys.len(), *new_key)?;

    Ok(())
}
