use star_frame::prelude::*;

/// Seeds for deriving a Vault PDA.
///
/// Each customer has exactly one vault, derived from the customer PDA.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"vault")]
pub struct VaultSeeds {
    /// The Customer PDA that owns this vault.
    pub owner: Pubkey,
}

/// A wash credit vault belonging to a customer.
///
/// Tracks available and escrowed credit balances. Credits move from
/// `balance` to `escrowed` during redemption (RedeemWash), and are
/// removed from `escrowed` upon claim (ClaimWash) or returned to
/// `balance` upon expiration (CrankExpireWash).
#[zero_copy(pod)]
#[derive(Default, Debug, Eq, PartialEq, ProgramAccount)]
#[program_account(seeds = VaultSeeds)]
pub struct VaultAccount {
    /// The Customer PDA that owns this vault.
    pub owner: Pubkey,
    /// Available (spendable) wash credits.
    pub balance: u64,
    /// Credits currently locked in pending receipts.
    pub escrowed: u64,
    /// Auto-incrementing counter for assigning unique receipt IDs.
    pub next_receipt_id: u64,
    /// Unix timestamp of the most recent credit purchase.
    pub last_purchase_ts: i64,
    /// Unix timestamp of the most recent wash redemption.
    pub last_redeem_ts: i64,
    /// PDA bump seed.
    pub bump: u8,
}
