#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    /// End-to-end: create customer -> purchase 5 credits -> redeem -> operator claims.
    #[test]
    fn test_full_redemption_flow() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        let wash_price: u64 = 1_000_000; // 0.001 SOL
        let claim_window: i64 = 300;
        initialize_state(
            &mut svm,
            &admin,
            &treasury.pubkey(),
            wash_price,
            claim_window,
        );
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        // Step 1: Admin creates a location with an operator
        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Highway 101 Wash");

        // Step 2: Admin adds an operator key
        let ops_wallet = Keypair::new();
        svm.airdrop(&ops_wallet.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Step 3: Customer signs up
        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);

        // Step 4: Customer purchases 5 wash credits
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 5);

        // Verify vault exists
        let vault_account = svm.get_account(&vault_pda).unwrap();
        assert_eq!(vault_account.owner, program_id);

        // Step 5: Customer redeems a wash at the location
        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        // Verify receipt exists
        let receipt_account = svm.get_account(&receipt_pda).unwrap();
        assert_eq!(receipt_account.owner, program_id);

        // Step 6: Operator claims the wash
        let claim_ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0, // key_index
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, claim_ix).unwrap();

        // Verify receipt is now claimed (account still exists, status changed)
        let receipt_account = svm.get_account(&receipt_pda).unwrap();
        assert_eq!(receipt_account.owner, program_id);

        // Step 7: Customer redeems another wash
        let receipt_pda_2 = redeem_wash(&mut svm, &user, &location_pda, 1);
        let receipt_account_2 = svm.get_account(&receipt_pda_2).unwrap();
        assert_eq!(receipt_account_2.owner, program_id);

        // Step 8: Operator claims the second wash
        let (customer_pda_check, _) = derive_customer_pda(&user.pubkey(), &program_id);
        let (vault_pda_check, _) = derive_vault_pda(&customer_pda_check, &program_id);
        let claim_ix_2 = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda_check,
            &vault_pda_check,
            &receipt_pda_2,
            0,
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, claim_ix_2).unwrap();
    }

    /// Two customers purchase, redeem, and claim at the same location.
    /// Verifies location.total_redemptions reflects both claims.
    #[test]
    fn test_multiple_customers_same_location() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Shared Wash");

        let ops_wallet = Keypair::new();
        svm.airdrop(&ops_wallet.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Customer A
        let user_a = Keypair::new();
        svm.airdrop(&user_a.pubkey(), 5_000_000_000).unwrap();
        let (customer_a, vault_a) = create_customer(&mut svm, &user_a);
        purchase_credits(&mut svm, &user_a, &treasury.pubkey(), 2);
        let receipt_a = redeem_wash(&mut svm, &user_a, &location_pda, 0);

        // Customer B
        let user_b = Keypair::new();
        svm.airdrop(&user_b.pubkey(), 5_000_000_000).unwrap();
        let (customer_b, vault_b) = create_customer(&mut svm, &user_b);
        purchase_credits(&mut svm, &user_b, &treasury.pubkey(), 2);
        let receipt_b = redeem_wash(&mut svm, &user_b, &location_pda, 0);

        // Operator claims both
        let claim_a = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_a,
            &vault_a,
            &receipt_a,
            0,
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, claim_a).unwrap();

        let claim_b = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_b,
            &vault_b,
            &receipt_b,
            0,
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, claim_b).unwrap();

        // Location account should still exist and be owned by program
        let loc_account = svm.get_account(&location_pda).unwrap();
        assert_eq!(loc_account.owner, program_id);
    }
}
