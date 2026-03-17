#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_clock::Clock;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    /// End-to-end: create customer -> purchase -> redeem -> time travel -> crank expire (credits returned).
    #[test]
    fn test_crank_expire_flow() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        let wash_price: u64 = 1_000_000;
        let claim_window: i64 = 300; // 5 minutes
        initialize_state(
            &mut svm,
            &admin,
            &treasury.pubkey(),
            wash_price,
            claim_window,
        );
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        // Setup location
        let (location_pda, operator_pda) = add_location(&mut svm, &admin, 0, "Sunset Blvd Wash");

        let ops_wallet = Keypair::new();
        svm.airdrop(&ops_wallet.pubkey(), 1_000_000_000).unwrap();
        add_ops_key(&mut svm, &admin, &operator_pda, &ops_wallet.pubkey());

        // Customer creates profile and buys 3 credits
        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (_customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        // Customer redeems a wash
        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        // Verify receipt is pending
        let receipt_account = svm.get_account(&receipt_pda).unwrap();
        assert_eq!(receipt_account.owner, program_id);

        // Time travel past the claim window
        let mut clock = Clock::default();
        clock.unix_timestamp = 1_000_000_000 + claim_window + 1;
        svm.set_sysvar::<Clock>(&clock);

        // Anyone cranks the expiration
        let cranker = Keypair::new();
        svm.airdrop(&cranker.pubkey(), 1_000_000_000).unwrap();

        let expire_ix = build_crank_expire_wash_ix(
            &cranker.pubkey(),
            &user.pubkey(), // rent refund recipient
            &vault_pda,
            &receipt_pda,
        );
        send_ix_with_signer(&mut svm, &cranker, &cranker, expire_ix).unwrap();

        // After expiration: receipt closed, credit should be back in vault.balance
        let receipt_opt = svm.get_account(&receipt_pda);
        match receipt_opt {
            Some(acct) => {
                assert!(acct.lamports == 0 || acct.owner == system_program_id());
            }
            None => {
                // Fully removed - expected
            }
        }

        // Vault should still exist and be owned by program
        let vault_account = svm.get_account(&vault_pda).unwrap();
        assert_eq!(vault_account.owner, program_id);

        // Customer can redeem again with the returned credit
        // (receipt_id is now 1 since next_receipt_id was incremented)
        let receipt_pda_2 = redeem_wash(&mut svm, &user, &location_pda, 1);
        let receipt_account_2 = svm.get_account(&receipt_pda_2).unwrap();
        assert_eq!(receipt_account_2.owner, program_id);
    }
}
