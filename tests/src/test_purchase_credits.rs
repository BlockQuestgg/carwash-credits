#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_purchase_credits_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        let wash_price: u64 = 1_000_000;
        initialize_state(&mut svm, &admin, &treasury.pubkey(), wash_price, 300);

        // Fund treasury so it's rent-exempt (system account must exist)
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);

        let quantity: u64 = 5;
        purchase_credits(&mut svm, &user, &treasury.pubkey(), quantity);

        // Verify vault account still owned by program
        let vault_account = svm.get_account(&vault_pda).unwrap();
        assert_eq!(vault_account.owner, program_id);

        // Verify customer account still owned by program
        let cust_account = svm.get_account(&customer_pda).unwrap();
        assert_eq!(cust_account.owner, program_id);
    }

    #[test]
    fn test_purchase_credits_zero_quantity_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        create_customer(&mut svm, &user);

        // Quantity of 0 should fail
        let ix = build_purchase_credits_ix(&user.pubkey(), &treasury.pubkey(), 0);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_purchase_credits_insufficient_sol_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let wash_price: u64 = 1_000_000_000; // 1 SOL per credit
        initialize_state(&mut svm, &admin, &treasury.pubkey(), wash_price, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let user = Keypair::new();
        // Give user only enough for rent, not enough for 10 credits at 1 SOL each
        svm.airdrop(&user.pubkey(), 100_000_000).unwrap();
        create_customer(&mut svm, &user);

        let ix = build_purchase_credits_ix(&user.pubkey(), &treasury.pubkey(), 10);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_purchase_credits_overflow_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        // Set wash_price to u64::MAX / 2 so that quantity 3 overflows
        let huge_price: u64 = u64::MAX / 2;
        initialize_state(&mut svm, &admin, &treasury.pubkey(), huge_price, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 10_000_000_000).unwrap();
        create_customer(&mut svm, &user);

        // quantity=3 * (u64::MAX/2) overflows u64
        let ix = build_purchase_credits_ix(&user.pubkey(), &treasury.pubkey(), 3);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_purchase_credits_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);
        svm.airdrop(&treasury.pubkey(), 1_000_000_000).unwrap();

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();
        create_customer(&mut svm, &user);

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        let ix = build_purchase_credits_ix(&user.pubkey(), &treasury.pubkey(), 1);
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }
}
