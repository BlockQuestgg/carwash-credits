#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_toggle_location_active_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (location_pda, _operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Toggle to inactive
        let ix = build_toggle_location_active_ix(&admin.pubkey(), &location_pda, 0);
        send_ix(&mut svm, &admin, ix).unwrap();

        // Verify location still exists
        let loc_account = svm.get_account(&location_pda).unwrap();
        assert_eq!(loc_account.owner, program_id);

        // Toggle back to active
        let ix2 = build_toggle_location_active_ix(&admin.pubkey(), &location_pda, 1);
        send_ix(&mut svm, &admin, ix2).unwrap();

        let loc_account2 = svm.get_account(&location_pda).unwrap();
        assert_eq!(loc_account2.owner, program_id);
    }

    #[test]
    fn test_toggle_location_active_unauthorized_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (location_pda, _operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();

        let ix = build_toggle_location_active_ix(&impostor.pubkey(), &location_pda, 0);
        let result = send_ix(&mut svm, &impostor, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_toggle_location_active_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (location_pda, _operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_toggle_location_active_ix(&admin.pubkey(), &location_pda, 0);
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }
}
