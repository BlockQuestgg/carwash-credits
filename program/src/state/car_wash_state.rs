use star_frame::prelude::*;

/// Seeds for deriving the CarWashState PDA.
///
/// The state account is a singleton -- no additional fields are needed
/// beyond the constant seed `"state"`.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"state")]
pub struct CarWashStateSeeds;

/// Global program configuration account.
///
/// Every non-admin instruction must reference this account to read
/// operational parameters (pricing, claim window, pause flag). A single
/// singleton account holds all operational config for simplicity.
///
/// This is an unsized account because it contains a dynamic list of
/// accepted SPL token mints.
#[unsized_type(program_account, seeds = CarWashStateSeeds)]
pub struct CarWashStateAccount {
    /// Master admin wallet -- the only key that can update this account.
    pub admin: Pubkey,
    /// Operator PDA that acts as the global admin operations keyring.
    pub admin_operator: Pubkey,
    /// SOL/token destination wallet for wash credit purchases.
    pub treasury: Pubkey,
    /// Price per single wash credit in lamports.
    pub wash_price_lamports: u64,
    /// Number of seconds operators have to claim a pending receipt
    /// before it can be expired via crank.
    pub claim_window_seconds: i64,
    /// Operations pause flag. 1 = all guarded operations paused, 0 = normal.
    pub cease_ops: u8,
    /// Auto-incrementing counter for assigning unique location IDs.
    pub next_location_id: u64,
    /// SPL token mints accepted for wash credit purchases.
    /// Empty list means SOL-only mode (v1 default).
    #[unsized_start]
    pub accepted_mints: List<Pubkey>,
}

#[unsized_impl]
impl CarWashStateAccount {
    /// Initializes the state account with the given parameters.
    ///
    /// Called once during [`InitializeState`]. Sets the sized portion
    /// of the account; the `accepted_mints` list starts empty.
    pub fn initialize(
        &mut self,
        admin: Pubkey,
        args: crate::instructions::initialize_state::InitializeStateArgs,
    ) {
        ***self = CarWashStateAccountSized {
            admin,
            admin_operator: Pubkey::default(),
            treasury: args.treasury,
            wash_price_lamports: args.wash_price_lamports,
            claim_window_seconds: args.claim_window_seconds,
            cease_ops: 0,
            next_location_id: 0,
        };
    }
}
