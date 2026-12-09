import MonetaryInvariants.MonetarySpec

namespace MonetaryInvariants

/-- Verified Constitutional Invariant: `conservation_of_value`. -/
theorem conservation_of_value : ConservationOfValueStmt := by
  intro t hValid
  unfold ValidValueTransition at hValid
  exact ⟨Nat.le_of_eq hValid, Nat.le_of_eq (Eq.symm hValid)⟩

/-- Verified Constitutional Invariant: `supply_cap_bound`. -/
theorem supply_cap_bound : SupplyCapBoundStmt := by
  intro s hValid
  unfold ValidEmissionStep at hValid
  exact ⟨Nat.le_trans (Nat.le_add_right s.circulatingSupply s.nextBlockSubsidy) hValid, hValid⟩

/-- Verified Constitutional Invariant: `no_double_spend`. -/
theorem no_double_spend : NoDoubleSpendStmt := by
  intro st id hValid hIn
  exact hValid.1 id hIn

end MonetaryInvariants
