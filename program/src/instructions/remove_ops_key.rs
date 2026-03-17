use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`RemoveOpsKey`] instruction.
#[derive(AccountSet)]
pub struct RemoveOpsKeyAccounts {
    /// The admin wallet. Must match `state.admin`.
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (verify admin, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Operator PDA to remove the key from. Relationship validated in body.
    #[cleanup(arg = NormalizeRent(()))]
    pub operator: Mut<Account<OperatorAccount>>,
    /// The Solana system program (needed for rent normalization).
    pub system_program: Program<System>,
}

/// Arguments for the [`RemoveOpsKey`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct RemoveOpsKey {
    /// Index of the key to remove from ops_keys.
    #[ix_args(&run)]
    pub key_index: u8,
}

/// Removes an operator wallet key from the Operator's ops_keys list by index.
///
/// Only the admin can remove operator keys. cease_ops check required.
#[star_frame_instruction]
fn RemoveOpsKey(accounts: &mut RemoveOpsKeyAccounts, key_index: &u8) -> Result<()> {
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
    let idx = *key_index as usize;
    ensure!(idx < ops_keys.len(), CarWashError::InvalidKeyIndex);
    ops_keys.remove(idx)?;

    Ok(())
}
