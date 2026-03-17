use star_frame::prelude::*;

pub mod error;
pub mod instructions;
pub mod state;

#[cfg(feature = "idl")]
use error::CarWashError;
use instructions::*;

/// The instruction set for the Car Wash Credits program.
///
/// Each variant maps to a single on-chain instruction with its own
/// AccountSet and business logic.
#[derive(InstructionSet)]
pub enum CarWashInstructionSet {
    /// Creates the global program state PDA.
    InitializeState(InitializeState),
    /// Updates program configuration fields.
    UpdateState(UpdateState),
    /// Registers a new car wash location with its operator keyring.
    AddLocation(AddLocation),
    /// Creates an operator keyring for an existing location.
    CreateOperator(CreateOperator),
    /// Adds an operator wallet to a location's keyring.
    AddOpsKey(AddOpsKey),
    /// Removes an operator wallet from a location's keyring.
    RemoveOpsKey(RemoveOpsKey),
    /// Creates a customer profile and vault for a wallet.
    CreateCustomer(CreateCustomer),
    /// Purchases wash credits with SOL.
    PurchaseCredits(PurchaseCredits),
    /// Initiates a wash at a location, creating a pending receipt.
    RedeemWash(RedeemWash),
    /// Operator claims a pending receipt, finalizing the wash.
    ClaimWash(ClaimWash),
    /// Expires an unclaimed receipt, returning credits to the customer.
    CrankExpireWash(CrankExpireWash),
    /// Toggles a location's active/inactive status.
    ToggleLocationActive(ToggleLocationActive),
}

/// The Car Wash Credits Solana program.
///
/// Manages anonymous customer profiles, wash credit purchases into
/// vaults, and a two-phase operator claim flow for redeeming credits
/// at car wash locations.
#[derive(StarFrameProgram)]
#[program(
    instruction_set = CarWashInstructionSet,
    id = "CWash11111111111111111111111111111111111111",
    errors = CarWashError,
)]
pub struct CarWashProgram;
