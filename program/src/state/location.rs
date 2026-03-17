use star_frame::prelude::*;

/// Seeds for deriving a Location PDA.
///
/// Each location is uniquely identified by the combination of the
/// parent state account and an auto-incrementing location ID.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"location")]
pub struct LocationSeeds {
    /// The CarWashState PDA this location belongs to.
    pub state: Pubkey,
    /// The location ID as little-endian bytes (`u64::to_le_bytes()`).
    pub location_id: [u8; 8],
}

/// A car wash location registered in the program.
///
/// Each location has a name, an active/inactive flag, and tracks
/// lifetime redemption counts. Locations are created by the admin
/// and referenced during wash redemption and claim flows.
#[zero_copy(pod)]
#[derive(Default, Debug, Eq, PartialEq, ProgramAccount)]
#[program_account(seeds = LocationSeeds)]
pub struct LocationAccount {
    /// The CarWashState PDA this location belongs to.
    pub state: Pubkey,
    /// Human-readable location name, UTF-8 encoded and null-padded.
    pub name: [u8; 32],
    /// Unique location identifier assigned from `state.next_location_id`.
    pub location_id: u64,
    /// Lifetime count of claimed washes at this location.
    pub total_redemptions: u64,
    /// Whether this location is active. 1 = active, 0 = inactive.
    pub is_active: u8,
    /// PDA bump seed.
    pub bump: u8,
}
