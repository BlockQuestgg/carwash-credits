#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_update_state_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Update wash price
        let ix = build_update_state_ix(&admin.pubkey(), None, Some(2_000_000), None, None);
        send_ix(&mut svm, &admin, ix).unwrap();

        // State account should still exist and be owned by program
        let program_id = carwash_program_id();
        let (state_pda, _) = derive_state_pda(&program_id);
        let account = svm.get_account(&state_pda).unwrap();
        assert_eq!(account.owner, program_id);
    }

    #[test]
    fn test_update_state_unauthorized_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Non-admin tries to update
        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();

        let ix = build_update_state_ix(&impostor.pubkey(), None, Some(2_000_000), None, None);
        let result = send_ix(&mut svm, &impostor, ix);
        assert!(result.is_err());
    }

    #[test]
    fn test_update_state_cease_ops() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Pause operations
        let ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(1));
        send_ix(&mut svm, &admin, ix).unwrap();

        // Un-pause operations (admin can always update state)
        let ix = build_update_state_ix(&admin.pubkey(), None, None, None, Some(0));
        send_ix(&mut svm, &admin, ix).unwrap();
    }
}
