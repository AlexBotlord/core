import UtxoAccumulatorSpec.AccumulatorSpec

namespace UtxoAccumulator

/-- Verified Core Invariant: `conservation_of_value_per_epoch`. -/
theorem conservation_of_value_per_epoch : ConservationOfValuePerEpochStmt := by
  intro t hValid
  unfold ValidValueTransition at hValid
  exact ⟨Nat.le_of_eq hValid, Nat.le_of_eq (Eq.symm hValid)⟩

/-- Verified Core Invariant: `no_double_spend_via_nullifier`. -/
theorem no_double_spend_via_nullifier : NoDoubleSpendViaNullifierStmt := by
  intro nt n hValid hIn
  exact hValid.1 n hIn

end UtxoAccumulator
