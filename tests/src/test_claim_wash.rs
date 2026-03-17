#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use litesvm::LiteSVM;
    use solana_keypair::Keypair;
    use solana_pubkey::Pubkey;
    use solana_signer::Signer;

    /// Sets up a full scenario: state, location, operator with key, customer with credits,
    /// and a pending receipt ready to be claimed.
    fn setup_pending_receipt() -> (
        LiteSVM,
        Keypair, // admin
        Keypair, // user
        Keypair, // operator wallet
        Pubkey,  // location_pda
        Pubkey,  // operator_pda
        Pubkey,  // customer_pda
        Pubkey,  // vault_pda
        Pubkey,  // receipt_pda
        Pubkey,  // treasury pubkey
    ) {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let _program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Wash Station");

        let ops_wallet = Keypair::new();
        svm.airdrop(&ops_wallet.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 5);

        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        (
            svm,
            admin,
            user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            treasury.pubkey(),
        )
    }

    #[test]
    fn test_claim_wash_success() {
        let (
            mut svm,
            _admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        let program_id = carwash_program_id();

        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0, // key_index
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix).unwrap();

        // Verify receipt still exists and is owned by program (status changed to claimed)
        let receipt_account = svm.get_account(&receipt_pda).unwrap();
        assert_eq!(receipt_account.owner, program_id);
    }

    #[test]
    fn test_claim_wash_wrong_operator_fails() {
        let (
            mut svm,
            _admin,
            _user,
            _ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Random wallet tries to claim
        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();

        let ix = build_claim_wash_ix(
            &impostor.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &impostor, &impostor, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_already_claimed_fails() {
        let (
            mut svm,
            _admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // First claim succeeds
        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix).unwrap();

        // Second claim should fail (receipt not pending)
        let ix2 = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix2);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_wrong_vault_fails() {
        let (
            mut svm,
            _admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            _vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Create a second customer to get a different vault
        let user2 = Keypair::new();
        svm.airdrop(&user2.pubkey(), 5_000_000_000).unwrap();
        let (_customer2_pda, vault2_pda) = create_customer(&mut svm, &user2);

        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault2_pda, // wrong vault
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_wrong_customer_fails() {
        let (
            mut svm,
            _admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            _customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Create a second customer
        let user2 = Keypair::new();
        svm.airdrop(&user2.pubkey(), 5_000_000_000).unwrap();
        let (customer2_pda, _vault2_pda) = create_customer(&mut svm, &user2);

        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer2_pda, // wrong customer
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_wrong_location_fails() {
        let (
            mut svm,
            admin,
            _user,
            ops_wallet,
            _location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Create a second location
        let (location2_pda, _operator2_pda) = add_location(&mut svm, &admin, 1, "Other Station");

        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location2_pda, // wrong location
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_wrong_operator_location_fails() {
        let (
            mut svm,
            admin,
            _user,
            _ops_wallet,
            location_pda,
            _operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Create a second location with its own operator
        let (_location2_pda, operator2_pda) = add_location(&mut svm, &admin, 1, "Other Station");
        let ops_wallet2 = Keypair::new();
        svm.airdrop(&ops_wallet2.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator2_pda, &ops_wallet2.pubkey());

        // Use operator from location B to claim receipt from location A
        let ix = build_claim_wash_ix(
            &ops_wallet2.pubkey(),
            &operator2_pda, // operator from location B
            &location_pda,  // receipt's location A
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet2, &ops_wallet2, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_invalid_key_index_fails() {
        let (
            mut svm,
            _admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Operator has only 1 key (index 0), try index 5
        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            5, // invalid key_index
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_claim_wash_cease_ops_fails() {
        let (
            mut svm,
            admin,
            _user,
            ops_wallet,
            location_pda,
            operator_pda,
            customer_pda,
            vault_pda,
            receipt_pda,
            _treasury,
        ) = setup_pending_receipt();

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        let result = send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, ix);
        assert!(result.is_err());
    }
}
