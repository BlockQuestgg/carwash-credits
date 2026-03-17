#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_signer::Signer;

    #[test]
    fn test_add_location_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let program_id = carwash_program_id();

        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Main Street Wash");

        // Verify location account
        let loc_account = svm.get_account(&location_pda).unwrap();
        assert_eq!(loc_account.owner, program_id);

        // Verify operator account was created alongside
        let op_account = svm.get_account(&operator_pda).unwrap();
        assert_eq!(op_account.owner, program_id);
    }

    #[test]
    fn test_add_multiple_locations() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let program_id = carwash_program_id();

        // Add three locations sequentially
        let (loc0, _) = add_location(&mut svm, &admin, 0, "Location A");
        let (loc1, _) = add_location(&mut svm, &admin, 1, "Location B");
        let (loc2, _) = add_location(&mut svm, &admin, 2, "Location C");

        // All should exist with distinct PDAs
        assert_ne!(loc0, loc1);
        assert_ne!(loc1, loc2);
        for loc in [loc0, loc1, loc2] {
            let account = svm.get_account(&loc).unwrap();
            assert_eq!(account.owner, program_id);
        }
    }

    #[test]
    fn test_add_location_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_add_location_ix(&admin.pubkey(), 0, location_name("Paused Location"));
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_add_location_wrong_id_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Try to add location with id=5 when next_location_id=0
        let ix = build_add_location_ix(&admin.pubkey(), 5, location_name("Bad ID"));
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }
}
