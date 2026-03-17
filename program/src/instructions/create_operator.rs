use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`CreateOperator`] instruction.
#[derive(AccountSet)]
pub struct CreateOperatorAccounts {
    /// The admin wallet. Must match `state.admin`. Funds account creation.
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (verify admin, check cease_ops).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    pub state: Seeded<Account<CarWashStateAccount>>,
    /// The Location PDA this operator belongs to. Relationship validated in body.
    pub location: Account<LocationAccount>,
    /// The Operator PDA to be created for the location.
    #[validate(arg = (
        Create(()),
        Seeds(OperatorSeeds { location: *self.location.pubkey() }),
    ))]
    pub operator: Init<Seeded<Account<OperatorAccount>>>,
    /// The Solana system program.
    pub system_program: Program<System>,
}

/// Arguments for the [`CreateOperator`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, InstructionArgs)]
pub struct CreateOperator;

/// Creates an Operator PDA for a location that doesn't already have one.
///
/// This is useful if a location was created without an operator, or if the
/// operator account needs to be recreated. cease_ops check required.
#[star_frame_instruction]
fn CreateOperator(accounts: &mut CreateOperatorAccounts) -> Result<()> {
    let state = accounts.state.data()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    ensure!(
        *accounts.admin.pubkey() == state.admin,
        CarWashError::AdminMismatch
    );
    drop(state);

    // Verify location belongs to this program state
    let location_data = accounts.location.data()?;
    ensure!(
        location_data.state == *accounts.state.pubkey(),
        CarWashError::AccountRelationshipMismatch
    );
    drop(location_data);

    accounts.operator.data_mut()?.initialize(
        crate::instructions::add_location::InitializeOperatorArgs {
            location: *accounts.location.pubkey(),
            admin: *accounts.admin.pubkey(),
        },
    );

    Ok(())
}
