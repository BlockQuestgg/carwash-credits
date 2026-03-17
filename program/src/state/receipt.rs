use star_frame::prelude::*;

/// Seeds for deriving a Receipt PDA.
///
/// Each receipt is uniquely identified by the parent vault and an
/// auto-incrementing receipt ID.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"receipt")]
pub struct ReceiptSeeds {
    /// The Vault PDA this receipt belongs to.
    pub vault: Pubkey,
    /// The receipt ID as little-endian bytes (`u64::to_le_bytes()`).
    pub receipt_id: [u8; 8],
}

/// A wash redemption receipt representing a pending, claimed, or expired wash.
///
/// Created by RedeemWash when a customer initiates a wash at a location.
/// Transitions through a state machine:
/// - **Pending (0):** Created, credits escrowed, waiting for operator claim.
/// - **Claimed (1):** Operator confirmed the wash via ClaimWash.
/// - **Expired (2):** Claim window elapsed, credits returned via CrankExpireWash.
#[zero_copy(pod)]
#[derive(Default, Debug, Eq, PartialEq, ProgramAccount)]
#[program_account(seeds = ReceiptSeeds)]
pub struct ReceiptAccount {
    /// The Customer PDA associated with this receipt.
    pub customer: Pubkey,
    /// The Vault PDA that holds the escrowed credits.
    pub vault: Pubkey,
    /// The Location PDA where the redemption was initiated.
    pub location: Pubkey,
    /// The operator wallet that claimed this receipt, or `Pubkey::default()` if unclaimed.
    pub claimed_by: Pubkey,
    /// Number of wash credits covered by this receipt.
    pub credits_amount: u64,
    /// Unix timestamp when this receipt was created.
    pub created_at: i64,
    /// Unix timestamp after which this receipt can be expired.
    /// Computed as `created_at + state.claim_window_seconds`.
    pub expires_at: i64,
    /// Unique receipt identifier within the parent vault.
    pub receipt_id: u64,
    /// Receipt status: 0 = pending, 1 = claimed, 2 = expired.
    pub status: u8,
    /// PDA bump seed.
    pub bump: u8,
}
