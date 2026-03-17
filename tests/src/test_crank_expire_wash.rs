#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use litesvm::LiteSVM;
    use solana_clock::Clock;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    /// Sets up a pending receipt scenario for crank expiration tests.
    fn setup_pending_receipt_for_crank() -> (
        LiteSVM,
        Keypair,               // admin
        Keypair,               // user
        solana_pubkey::Pubkey, // vault_pda
        solana_pubkey::Pubkey, // receipt_pda
    ) {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let claim_window: i64 = 300; // 5 minutes
        initialize_state(
            &mut svm,
            &admin,
            &treasury.pubkey(),
            1_000_000,
            claim_window,
        );
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, _) = add_location(&mut svm, &admin, 0, "Wash Station");

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (_customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        (svm, admin, user, vault_pda, receipt_pda)
    }

    #[test]
    fn test_crank_expire_wash_success() {
        let (mut svm, _admin, user, vault_pda, receipt_pda) = setup_pending_receipt_for_crank();

        // Time travel past the claim window (300 seconds + 1)
        let mut clock = Clock::default();
        clock.unix_timestamp = 1_000_000_000 + 301; // well past any reasonable expiry
        svm.set_sysvar::<Clock>(&clock);

        let cranker = Keypair::new();
        svm.airdrop(&cranker.pubkey(), 1_000_000_000).unwrap();

        let ix = build_crank_expire_wash_ix(
            &cranker.pubkey(),
            &user.pubkey(), // customer_authority receives rent
            &vault_pda,
            &receipt_pda,
        );
        send_ix_with_signer(&mut svm, &cranker, &cranker, ix).unwrap();

        // After expiration, receipt account should be closed (no longer exists or has 0 lamports)
        let receipt_opt = svm.get_account(&receipt_pda);
        // Receipt should either not exist or have zero data after close
        match receipt_opt {
            Some(acct) => {
                // If the account still shows up, it should have 0 lamports or be
                // owned by system program (closed)
                assert!(acct.lamports == 0 || acct.owner == system_program_id());
            }
            None => {
                // Account fully removed - expected
            }
        }
    }

    #[test]
    fn test_crank_expire_wash_not_expired_fails() {
        let (mut svm, _admin, user, vault_pda, receipt_pda) = setup_pending_receipt_for_crank();

        // Do NOT time travel - receipt is still within claim window
        let cranker = Keypair::new();
        svm.airdrop(&cranker.pubkey(), 1_000_000_000).unwrap();

        let ix =
            build_crank_expire_wash_ix(&cranker.pubkey(), &user.pubkey(), &vault_pda, &receipt_pda);
        let result = send_ix_with_signer(&mut svm, &cranker, &cranker, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_crank_expire_wash_anyone_can_crank() {
        let (mut svm, _admin, user, vault_pda, receipt_pda) = setup_pending_receipt_for_crank();

        // Time travel past expiry
        let mut clock = Clock::default();
        clock.unix_timestamp = 1_000_000_000 + 301;
        svm.set_sysvar::<Clock>(&clock);

        // Random person can crank (permissionless)
        let random_cranker = Keypair::new();
        svm.airdrop(&random_cranker.pubkey(), 1_000_000_000)
            .unwrap();

        let ix = build_crank_expire_wash_ix(
            &random_cranker.pubkey(),
            &user.pubkey(),
            &vault_pda,
            &receipt_pda,
        );
        send_ix_with_signer(&mut svm, &random_cranker, &random_cranker, ix).unwrap();
    }

    #[test]
    fn test_crank_expire_wrong_vault_fails() {
        let (mut svm, _admin, user, _vault_pda, receipt_pda) = setup_pending_receipt_for_crank();

        // Create a second customer to get a different vault
        let user2 = Keypair::new();
        svm.airdrop(&user2.pubkey(), 5_000_000_000).unwrap();
        let (_customer2_pda, vault2_pda) = create_customer(&mut svm, &user2);

        // Time travel past the claim window
        let mut clock = Clock::default();
        clock.unix_timestamp = 1_000_000_000 + 301;
        svm.set_sysvar::<Clock>(&clock);

        let cranker = Keypair::new();
        svm.airdrop(&cranker.pubkey(), 1_000_000_000).unwrap();

        let ix = build_crank_expire_wash_ix(
            &cranker.pubkey(),
            &user.pubkey(),
            &vault2_pda, // wrong vault
            &receipt_pda,
        );
        let result = send_ix_with_signer(&mut svm, &cranker, &cranker, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_crank_expire_already_claimed_fails() {
        // Setup: state, location, operator with key, customer with credits, pending receipt
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let claim_window: i64 = 300;
        initialize_state(
            &mut svm,
            &admin,
            &treasury.pubkey(),
            1_000_000,
            claim_window,
        );
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Wash Station");

        let ops_wallet = Keypair::new();
        svm.airdrop(&ops_wallet.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        // Claim the receipt first
        let claim_ix = build_claim_wash_ix(
            &ops_wallet.pubkey(),
            &operator_pda,
            &location_pda,
            &customer_pda,
            &vault_pda,
            &receipt_pda,
            0,
        );
        send_ix_with_signer(&mut svm, &ops_wallet, &ops_wallet, claim_ix).unwrap();

        // Time travel past expiry
        let mut clock = Clock::default();
        clock.unix_timestamp = 1_000_000_000 + claim_window + 1;
        svm.set_sysvar::<Clock>(&clock);

        // Try to crank the already-claimed receipt
        let cranker = Keypair::new();
        svm.airdrop(&cranker.pubkey(), 1_000_000_000).unwrap();
        let crank_ix =
            build_crank_expire_wash_ix(&cranker.pubkey(), &user.pubkey(), &vault_pda, &receipt_pda);
        let result = send_ix_with_signer(&mut svm, &cranker, &cranker, crank_ix);
        assert!(result.is_err());
    }
}
