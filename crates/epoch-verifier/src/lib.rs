//! Frozen `EpochStarkVerifier` trait contract defined in `genesis_spec.md` Section 3.

pub use core_types::{EpochId, Hash32, SpecError, MAX_EPOCH_VERIFY_MS};

/// Verifies a 10-second epoch STARK proof within the strict 50ms local latency budget.
pub trait EpochStarkVerifier {
    fn verify_epoch_proof(
        &self,
        epoch: EpochId,
        prev_state_root: Hash32,
        next_state_root: Hash32,
        dispute_lane_root: Hash32,
        proof_bytes: &[u8],
        max_verify_ms: u64,
    ) -> Result<(), SpecError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubStarkVerifier;

    impl EpochStarkVerifier for StubStarkVerifier {
        fn verify_epoch_proof(
            &self,
            _epoch: EpochId,
            _prev_state_root: Hash32,
            _next_state_root: Hash32,
            _dispute_lane_root: Hash32,
            proof_bytes: &[u8],
            max_verify_ms: u64,
        ) -> Result<(), SpecError> {
            if max_verify_ms == 0 || max_verify_ms > MAX_EPOCH_VERIFY_MS {
                return Err(SpecError::VerificationTimeout);
            }
            if proof_bytes.is_empty() {
                return Err(SpecError::InvalidStarkProof);
            }
            Ok(())
        }
    }

    #[test]
    fn verifier_enforces_50ms_budget_and_nonempty_proof() {
        let verifier = StubStarkVerifier;
        let root = [1u8; 32];
        assert_eq!(
            verifier.verify_epoch_proof(1, root, root, root, &[0xAA], MAX_EPOCH_VERIFY_MS),
            Ok(())
        );
        assert_eq!(
            verifier.verify_epoch_proof(1, root, root, root, &[0xAA], 51),
            Err(SpecError::VerificationTimeout)
        );
        assert_eq!(
            verifier.verify_epoch_proof(1, root, root, root, &[], MAX_EPOCH_VERIFY_MS),
            Err(SpecError::InvalidStarkProof)
        );
    }
}
