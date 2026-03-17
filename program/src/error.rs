use star_frame::prelude::*;

/// Errors that can be returned by the Car Wash Credits program.
#[star_frame_error]
pub enum CarWashError {
    /// All non-admin operations are paused via the cease_ops flag.
    #[msg("Operations are paused")]
    OperationsPaused,
    /// The signer is not authorized for this action.
    #[msg("Unauthorized access")]
    Unauthorized,
    /// The provided key_index does not correspond to a valid operator key.
    #[msg("Invalid operator key index")]
    InvalidKeyIndex,
    /// The vault does not have enough credits for the requested operation.
    #[msg("Insufficient credits in vault")]
    InsufficientCredits,
    /// The target location is not currently active.
    #[msg("Location is inactive")]
    LocationInactive,
    /// The receipt is not in pending status and cannot be claimed.
    #[msg("Receipt is not in pending status")]
    ReceiptNotPending,
    /// The receipt has not yet expired and cannot be cranked.
    #[msg("Receipt has not expired")]
    ReceiptNotExpired,
    /// Arithmetic overflow during calculation.
    #[msg("Arithmetic overflow")]
    Overflow,
    /// The provided quantity is invalid (e.g., zero).
    #[msg("Invalid quantity")]
    InvalidQuantity,
    /// The signer does not match the admin stored in program state.
    #[msg("Admin does not match state admin")]
    AdminMismatch,
    /// The provided receipt ID does not match the expected next receipt ID.
    #[msg("Receipt ID does not match expected value")]
    ReceiptIdMismatch,
    /// The operator key at the given index does not match the signer.
    #[msg("Operator key does not match signer")]
    OperatorKeyMismatch,
    /// Two related accounts reference mismatched on-chain data.
    #[msg("Account relationship mismatch")]
    AccountRelationshipMismatch,
}
