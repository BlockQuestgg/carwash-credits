use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`ToggleLocationActive`] instruction.
#[derive(AccountSet)]
pub struct ToggleLocationActiveAccounts {
    /// The admin wallet. Must match `state.admin`.
    pub admin: Signer<SystemAccount>,
    /// The CarWashState PDA (verify admin, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Location PDA to toggle.
    pub location: Mut<Account<LocationAccount>>,
}

/// Arguments for the [`ToggleLocationActive`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct ToggleLocationActive {
    /// The new active flag: 1 = active, 0 = inactive.
    #[ix_args(&run)]
    pub is_active: u8,
}

/// Toggles a location's active/inactive status.
///
/// Only the admin can change a location's active state. This allows
/// pausing redemptions at specific locations without using the global
/// cease_ops flag. cease_ops check required.
#[star_frame_instruction]
fn ToggleLocationActive(accounts: &mut ToggleLocationActiveAccounts, is_active: &u8) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    ensure!(
        *accounts.admin.pubkey() == state.admin,
        CarWashError::AdminMismatch
    );
    drop(state);

    // Verify location belongs to this program state
    let mut location = accounts.location.data_mut()?;
    ensure!(
        location.state == *accounts.state.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );

    location.is_active = *is_active;

    Ok(())
}
