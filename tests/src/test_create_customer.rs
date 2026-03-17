#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_create_customer_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();

        let (customer_pda, vault_pda) = create_customer(&mut svm, &user);

        // Verify customer account
        let cust_account = svm.get_account(&customer_pda).unwrap();
        assert_eq!(cust_account.owner, program_id);

        // Verify vault account
        let vault_account = svm.get_account(&vault_pda).unwrap();
        assert_eq!(vault_account.owner, program_id);
    }

    #[test]
    fn test_create_customer_duplicate_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();

        // First creation succeeds
        create_customer(&mut svm, &user);

        // Second creation should fail (PDA already exists)
        let ix = build_create_customer_ix(&user.pubkey());
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_create_customer_cease_ops_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Pause operations
        let pause_ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, pause_ix).unwrap();

        // Try to create customer while paused
        let user = Keypair::new();
        svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();

        let ix = build_create_customer_ix(&user.pubkey());
        let result = send_ix(&mut svm, &user, ix);
        assert!(result.is_err());
    }
}
