import Plonky3VerifierSpec.VerifierSpec

namespace Plonky3Verifier

/-- Verified Core Invariant: `epoch_verifier_soundness_bound`. -/
theorem epoch_verifier_soundness_bound : EpochVerifierSoundnessBoundStmt := by
  intro ctx hAccept
  exact ⟨hAccept.2.1, hAccept.2.2⟩

end Plonky3Verifier
