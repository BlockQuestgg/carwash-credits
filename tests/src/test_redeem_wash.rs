#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_redeem_wash_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, _operator_pda) = add_location(&mut svm, &admin, 0, "Wash Station");

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (_customer_pda, vault_pda) = create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        // Redeem first wash (receipt_id=0)
        let receipt_pda = redeem_wash(&mut svm, &user, &location_pda, 0);

        // Verify receipt account exists
        let receipt_account = svm.get_account(&receipt_pda).unwrap();
        assert_eq!(receipt_account.owner, program_id);

        // Verify vault still exists
        let vault_account = svm.get_account(&vault_pda).unwrap();
        assert_eq!(vault_account.owner, program_id);
    }

    #[test]
    fn test_redeem_wash_insufficient_credits_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, _) = add_location(&mut svm, &admin, 0, "Wash Station");

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        create_customer(&mut svm, &user);
        // No credits purchased

        let ix = build_redeem_wash_ix(&user.pubkey(), &location_pda, 0);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_redeem_wash_wrong_receipt_id_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, _) = add_location(&mut svm, &admin, 0, "Wash Station");

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        // Try receipt_id=5 when next_receipt_id=0
        let ix = build_redeem_wash_ix(&user.pubkey(), &location_pda, 5);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_redeem_wash_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let (location_pda, _) = add_location(&mut svm, &admin, 0, "Wash Station");

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        create_customer(&mut svm, &user);
        purchase_credits(&mut svm, &user, &treasury.pubkey(), 3);

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_redeem_wash_ix(&user.pubkey(), &location_pda, 0);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }
}
