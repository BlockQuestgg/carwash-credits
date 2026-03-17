#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_remove_ops_key_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let ops_wallet = Keypair::new();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Remove the key at index 0
        let ix = build_remove_ops_key_ix(&admin.pubkey(), &operator_pda, 0);
        send_ix(&mut svm, &admin, ix).unwrap();

        let account = svm.get_account(&operator_pda).unwrap();
        assert_eq!(account.owner, program_id);
    }

    #[test]
    fn test_remove_ops_key_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let ops_wallet = Keypair::new();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_remove_ops_key_ix(&admin.pubkey(), &operator_pda, 0);
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_ops_key_middle_then_claim() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Add 3 operator keys
        let ops1 = Keypair::new();
        let ops2 = Keypair::new();
        let ops3 = Keypair::new();
        svm.airdrop(&ops1.pubkey(), 1_000_000_000).unwrap();
        svm.airdrop(&ops2.pubkey(), 1_000_000_000).unwrap();
        svm.airdrop(&ops3.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops1.pubkey());
        add_ops_key(&mut svm, &admin, &operator_pda, &ops2.pubkey());
        add_ops_key(&mut svm, &admin, &operator_pda, &ops3.pubkey());

        // Remove middle key (index 1 = ops2)
        let remove_ix = build_remove_ops_key_ix(&admin.pubkey(), &operator_pda, 1);
        send_ix(&mut svm, &admin, remove_ix).unwrap();

        // Now ops3 should be at index 1, create a customer/receipt and claim with ops3 at index 1
        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 1);
        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        let claim_ix = build_claim_wash_ix(
            &ops3.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            1, // ops3 is now at index 1 after removal
        );
        send_ix_with_signer(&mut svm, &ops3, &ops3, claim_ix).unwrap();
    }

    #[test]
    fn test_remove_ops_key_invalid_index_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Operator has no keys yet, so index 0 is invalid
        let ix = build_remove_ops_key_ix(&admin.pubkey(), &operator_pda, 0);
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_ops_key_unauthorized_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (_location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        let ops_wallet = Keypair::new();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();

        let ix = build_remove_ops_key_ix(&impostor.pubkey(), &operator_pda, 0);
        let result = send_ix(&mut svm, &impostor, ix);
        assert!(result.is_err());
    }
}
