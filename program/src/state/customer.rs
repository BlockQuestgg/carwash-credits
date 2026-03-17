use star_frame::prelude::*;

/// Seeds for deriving a Customer PDA.
///
/// Each wallet can create exactly one customer profile, derived from
/// the wallet's public key.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"customer")]
pub struct CustomerSeeds {
    /// The wallet public key that owns this customer profile.
    pub authority: Pubkey,
}

/// An anonymous customer profile linked to a wallet.
///
/// Stores no personal data -- only the owning wallet and aggregate
/// lifetime statistics. Created once per wallet via CreateCustomer.
#[zero_copy(pod)]
#[derive(Default, Debug, Eq, PartialEq, ProgramAccount)]
#[program_account(seeds = CustomerSeeds)]
pub struct CustomerAccount {
    /// The wallet that owns this customer profile.
    pub authority: Pubkey,
    /// Lifetime total of wash credits purchased across all transactions.
    pub total_purchased: u64,
    /// Lifetime total of wash credits redeemed (claimed receipts only).
    pub total_redeemed: u64,
    /// Unix timestamp when this customer profile was created.
    pub created_at: i64,
    /// PDA bump seed.
    pub bump: u8,
}
