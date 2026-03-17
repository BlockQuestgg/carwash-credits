use star_frame::prelude::*;

use crate::error::CarWashError;
use crate::state::*;

/// Accounts required by the [`AddLocation`] instruction.
#[derive(AccountSet)]
#[validate(arg = &[u8; 8])]
pub struct AddLocationAccounts {
    /// The admin wallet. Must match `state.admin`. Funds account creation.
    #[validate(funder)]
    pub admin: Signer<Mut<SystemAccount>>,
    /// The CarWashState PDA (read next_location_id, verify admin).
    #[validate(arg = Seeds(CarWashStateSeeds))]
    #[cleanup(arg = NormalizeRent(()))]
    pub state: Mut<Seeded<Account<CarWashStateAccount>>>,
    /// The Location PDA to be created. Seeds provided from instruction validate arg.
    #[validate(arg = (
        Create(()),
        Seeds(LocationSeeds {
            state: *self.state.pubkey(),
            location_id: *arg,
        }),
    ))]
    pub location: Init<Seeded<Account<LocationAccount>>>,
    /// The Operator PDA to be created for this location.
    #[validate(arg = (
        Create(()),
        Seeds(OperatorSeeds { location: *self.location.pubkey() }),
    ))]
    pub operator: Init<Seeded<Account<OperatorAccount>>>,
    /// The Solana system program.
    pub system_program: Program<System>,
}

/// Arguments for the [`AddLocation`] instruction.
#[derive(BorshSerialize, BorshDeserialize, Debug, Copy, Clone, InstructionArgs)]
pub struct AddLocation {
    /// Human-readable location name (UTF-8, null-padded to 32 bytes).
    #[ix_args(run)]
    pub name: [u8; 32],
    /// The expected location ID as le bytes for PDA derivation.
    /// Client reads `state.next_location_id` and converts to `u64::to_le_bytes()`.
    #[ix_args(&validate)]
    pub location_id: [u8; 8],
}

/// Arguments passed to [`OperatorAccount::initialize`].
#[derive(Debug, Copy, Clone)]
pub struct InitializeOperatorArgs {
    /// The Location PDA this operator belongs to.
    pub location: Pubkey,
    /// The admin who manages this keyring.
    pub admin: Pubkey,
}

/// Creates a new Location PDA and its associated Operator PDA.
///
/// The caller must provide the current `state.next_location_id` as `location_id`
/// for PDA derivation. The instruction validates this matches state and increments
/// the counter. cease_ops check required.
#[star_frame_instruction]
fn AddLocation(accounts: &mut AddLocationAccounts, name: [u8; 32]) -> Result<()> {
    let mut state = accounts.state.data_mut()?;
    ensure!(state.cease_ops == 0, CarWashError::OperationsPaused);
    ensure!(
        *accounts.admin.pubkey() == state.admin,
        CarWashError::AdminMismatch
    );

    let location_id_bytes = accounts.location.access_seeds().seeds.location_id;
    let location_id_val = u64::from_le_bytes(location_id_bytes);
    ensure!(
        location_id_val == state.next_location_id,
        CarWashError::Unauthorized
    );
    state.next_location_id = location_id_val
        .checked_add(1)
        .ok_or(error!(CarWashError::Overflow))?;
    drop(state);

    **accounts.location.data_mut()? = LocationAccount {
        state: *accounts.state.pubkey(),
        name,
        location_id: location_id_val,
        total_redemptions: 0,
        is_active: 1,
        bump: accounts.location.access_seeds().bump,
    };

    accounts
        .operator
        .data_mut()?
        .initialize(InitializeOperatorArgs {
            location: *accounts.location.pubkey(),
            admin: *accounts.admin.pubkey(),
        });

    Ok(())
}
