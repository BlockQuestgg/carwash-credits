#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_signer::Signer;

    #[test]
    fn test_initialize_state_success() {
        let (mut svm, admin) = setup();
        let program_id = carwash_program_id();
        let treasury = treasury_keypair();
        let wash_price: u64 = 1_000_000; // 0.001 SOL
        let claim_window: i64 = 300; // 5 minutes

        let ix = build_initialize_state_ix(
            &admin.pubkey(),
            &treasury.pubkey(),
            wash_price,
            claim_window,
        );
        send_ix(&mut svm, &admin, ix).unwrap();

        // Verify state account exists and is owned by the program
        let (state_pda, _) = derive_state_pda(&program_id);
        let account = svm.get_account(&state_pda).unwrap();
        assert_eq!(account.owner, program_id);
        assert!(!account.data.is_empty());
    }

    #[test]
    fn test_initialize_state_duplicate_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();

        // First init succeeds
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Second init should fail (PDA already exists)
        let ix = build_initialize_state_ix(&admin.pubkey(), &treasury.pubkey(), 1_000_000, 300);
        let result = send_ix(&mut svm, &admin, ix);
        assert!(result.is_err());
    }
}
