//! Frozen `ShieldedAccumulator` trait contract defined in `genesis_spec.md` Section 3.

pub use core_types::{Hash32, SpecError};

/// Stateless UTXO accumulator (shielded by default; selective viewing keys supported).
pub trait ShieldedAccumulator {
    type Witness;
    type NoteCommitment;
    type Nullifier;

    fn root(&self) -> Hash32;
    fn verify_membership(&self, note: &Self::NoteCommitment, witness: &Self::Witness) -> bool;
    fn apply_epoch_delta(
        &mut self,
        nullifiers: &[Self::Nullifier],
        new_notes: &[Self::NoteCommitment],
        epoch_proof: &[u8],
    ) -> Result<Hash32, SpecError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyAccumulator {
        current_root: Hash32,
    }

    impl ShieldedAccumulator for DummyAccumulator {
        type Witness = Vec<Hash32>;
        type NoteCommitment = Hash32;
        type Nullifier = Hash32;

        fn root(&self) -> Hash32 {
            self.current_root
        }

        fn verify_membership(&self, note: &Self::NoteCommitment, witness: &Self::Witness) -> bool {
            !witness.is_empty() && witness[0] == *note
        }

        fn apply_epoch_delta(
            &mut self,
            _nullifiers: &[Self::Nullifier],
            new_notes: &[Self::NoteCommitment],
            epoch_proof: &[u8],
        ) -> Result<Hash32, SpecError> {
            if epoch_proof.is_empty() {
                return Err(SpecError::InvalidStarkProof);
            }
            if let Some(last) = new_notes.last() {
                self.current_root = *last;
            }
            Ok(self.current_root)
        }
    }

    #[test]
    fn accumulator_trait_contract_compiles_and_executes() {
        let mut acc = DummyAccumulator {
            current_root: [0u8; 32],
        };
        let note = [7u8; 32];
        assert!(acc.verify_membership(&note, &vec![note]));
        assert_eq!(
            acc.apply_epoch_delta(&[], &[note], &[]),
            Err(SpecError::InvalidStarkProof)
        );
        assert_eq!(acc.apply_epoch_delta(&[], &[note], &[1u8]), Ok(note));
        assert_eq!(acc.root(), note);
    }
}
