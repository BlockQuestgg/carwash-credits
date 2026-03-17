use star_frame::prelude::*;

/// Seeds for deriving an Operator PDA.
///
/// Each location has exactly one operator account, derived from the
/// location PDA.
#[derive(Debug, GetSeeds, Clone)]
#[get_seeds(seed_const = b"operator")]
pub struct OperatorSeeds {
    /// The Location PDA this operator set belongs to.
    pub location: Pubkey,
}

/// A keyring of authorized operator wallets for a specific location.
///
/// Operators are wallets authorized to claim pending wash receipts at
/// their assigned location. The admin manages this keyring via
/// AddOpsKey / RemoveOpsKey instructions. Operator instructions pass
/// a `key_index` argument and the program validates that the signer
/// matches `ops_keys[key_index]`.
///
/// This is an unsized account because the ops_keys list grows dynamically.
#[unsized_type(program_account, seeds = OperatorSeeds)]
pub struct OperatorAccount {
    /// The Location PDA this operator set belongs to.
    pub location: Pubkey,
    /// Authority who manages this keyring (must equal `state.admin`).
    pub admin: Pubkey,
    /// Dynamic list of authorized operator wallet public keys.
    #[unsized_start]
    pub ops_keys: List<Pubkey>,
}

#[unsized_impl]
impl OperatorAccount {
    /// Initializes the operator account with the given parameters.
    ///
    /// Called during [`AddLocation`] or [`CreateOperator`]. Sets the
    /// sized portion of the account; the `ops_keys` list starts empty.
    pub fn initialize(&mut self, args: crate::instructions::add_location::InitializeOperatorArgs) {
        ***self = OperatorAccountSized {
            location: args.location,
            admin: args.admin,
        };
    }
}
