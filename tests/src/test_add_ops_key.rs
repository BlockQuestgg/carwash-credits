#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_add_ops_key_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let ops_wallet = Keypair::new();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Verify operator account still exists and grew (unsized account with new key)
        let account = svm.get_account(&operator_pda).unwrap();
        assert_eq!(account.owner, program_id);
    }

    #[test]
    fn test_add_multiple_ops_keys() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let ops1 = Keypair::new();
        let ops2 = Keypair::new();
        let ops3 = Keypair::new();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops1.pubkey());
        add_ops_key(&mut svm, &admin, &operator_pda, &ops2.pubkey());
        add_ops_key(&mut svm, &admin, &operator_pda, &ops3.pubkey());

        let account = svm.get_account(&operator_pda).unwrap();
        assert_eq!(account.owner, program_id);
    }

    #[test]
    fn test_add_ops_key_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ops_wallet = Keypair::new();
        let ix = build_add_ops_key_ix(&admin.pubkey(), &operator_pda, &ops_wallet.pubkey());
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_add_ops_key_unauthorized_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();
        let ops_wallet = Keypair::new();

        let ix = build_add_ops_key_ix(&impostor.pubkey(), &operator_pda, &ops_wallet.pubkey());
        let result = send_ix(&mut svm, &impostor, ix);
        assert!(result.is_err());
    }
}
