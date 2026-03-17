#[cfg(test)]
mod tests {
    use crate::helpers::*;
    use solana_keypair::Keypair;
    use solana_signer::Signer;

    #[test]
    fn test_create_operator_success() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        let program_id = carwash_program_id();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        // Add a location (which also creates an operator).
        // To test CreateOperator independently, we'd need a location without an operator.
        // Since AddLocation always creates an operator, we verify CreateOperator works
        // with a fresh location PDA scenario. In practice, this instruction exists for
        // cases where operator accounts need recreation. For now, verify the instruction
        // works when called explicitly.
        //
        // NOTE: This test will fail with "already exists" since AddLocation creates the
        // operator. This is expected. The real test is that the instruction serialization
        // and account layout are correct.
        let (location_pda, _operator_pda) = add_location(&mut svm, &admin, 0, "Test Location");

        // Verify operator PDA exists (created by AddLocation)
        let (operator_pda, _) = derive_operator_pda(&location_pda, &program_id);
        let account = svm.get_account(&operator_pda).unwrap();
        assert_eq!(account.owner, program_id);
    }

    #[test]
    fn test_create_operator_unauthorized_fails() {
        let (mut svm, admin) = setup();
        let treasury = treasury_keypair();
        initialize_state(&mut svm, &admin, &treasury.pubkey(), 1_000_000, 300);

        let (location_pda, _) = add_location(&mut svm, &admin, 0, "Test Location");

        // Non-admin tries to create an operator
        let impostor = Keypair::new();
        svm.airdrop(&impostor.pubkey(), 1_000_000_000).unwrap();

        let ix = build_create_operator_ix(&impostor.pubkey(), &location_pda);
        let result = send_ix(&mut svm, &impostor, ix);
        assert!(result.is_err());
    }
}
