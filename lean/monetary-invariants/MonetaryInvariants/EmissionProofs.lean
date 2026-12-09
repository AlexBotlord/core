import MonetaryInvariants.EmissionSpec

namespace MonetaryInvariants

/-- Verified Theorem: For every halving epoch `e ≥ 33`, `epochSubsidy e = 0`. -/
theorem epoch_subsidy_zero_after_33 : EpochSubsidyZeroAfter33Stmt := by
  intro e hGe
  unfold epochSubsidy initialSubsidy
  have hPow : 2 ^ 33 ≤ 2 ^ e := Nat.pow_le_pow_right (by decide : 0 < 2) hGe
  have hLt : 5000000000 < 2 ^ e := Nat.lt_of_lt_of_le (by decide : 5000000000 < 2 ^ 33) hPow
  exact Nat.div_eq_of_lt hLt

private theorem cumulativeEpochSupply_mono :
    ∀ m n : Nat, m ≤ n → cumulativeEpochSupply m ≤ cumulativeEpochSupply n := by
  intro m n hLe
  induction n with
  | zero =>
    have hEq : m = 0 := Nat.eq_zero_of_le_zero hLe
    subst hEq
    exact Nat.le_refl 0
  | succ k ih =>
    cases Nat.eq_or_lt_of_le hLe with
    | inl hEq =>
      subst hEq
      exact Nat.le_refl _
    | inr hLt =>
      have hMk : m ≤ k := Nat.le_of_lt_succ hLt
      exact Nat.le_trans (ih hMk) (Nat.le_add_right _ _)

private theorem cumulativeEpochSupply_eq_33 :
    ∀ n : Nat, 33 ≤ n → cumulativeEpochSupply n = cumulativeEpochSupply 33 := by
  intro n hGe
  induction n with
  | zero => omega
  | succ k ih =>
    by_cases hK : 33 ≤ k
    · have hZero : epochSubsidy k = 0 := epoch_subsidy_zero_after_33 k hK
      simp [cumulativeEpochSupply, hZero, ih hK]
    · have hEq : k + 1 = 33 := by omega
      rw [hEq]

private theorem cumulativeEpochSupply_33_le_cap :
    cumulativeEpochSupply 33 ≤ maxSupplyCap := by
  decide

/-- Verified Theorem: For all `n : Nat`, `cumulativeEpochSupply n ≤ maxSupplyCap`. -/
theorem cumulative_epoch_supply_le_cap : CumulativeEpochSupplyLeCapStmt := by
  intro n
  by_cases h : n ≤ 33
  · exact Nat.le_trans (cumulativeEpochSupply_mono n 33 h) cumulativeEpochSupply_33_le_cap
  · have hGe : 33 ≤ n := by omega
    rw [cumulativeEpochSupply_eq_33 n hGe]
    exact cumulativeEpochSupply_33_le_cap

/-- Exact closed-form decomposition of `cumulativeBlockSupply h` into full epochs plus partial epoch blocks. -/
theorem cumulative_block_supply_eq_partial (h : Nat) :
    cumulativeBlockSupply h =
      cumulativeEpochSupply (h / halvingInterval) +
      (h % halvingInterval) * epochSubsidy (h / halvingInterval) := by
  induction h with
  | zero =>
    simp [cumulativeBlockSupply, cumulativeEpochSupply, halvingInterval]
  | succ k ih =>
    simp only [cumulativeBlockSupply, blockSubsidy, ih]
    have hModLt : k % halvingInterval < halvingInterval :=
      Nat.mod_lt k (by decide : 0 < halvingInterval)
    by_cases hWrap : k % halvingInterval + 1 < halvingInterval
    · have hDiv : (k + 1) / halvingInterval = k / halvingInterval := by
        unfold halvingInterval at *; omega
      have hMod : (k + 1) % halvingInterval = k % halvingInterval + 1 := by
        unfold halvingInterval at *; omega
      rw [hDiv, hMod, Nat.add_assoc, ← Nat.succ_mul]
    · have hEqMod : k % halvingInterval + 1 = halvingInterval := by
        unfold halvingInterval at *; omega
      have hDiv : (k + 1) / halvingInterval = k / halvingInterval + 1 := by
        unfold halvingInterval at *; omega
      have hMod : (k + 1) % halvingInterval = 0 := by
        unfold halvingInterval at *; omega
      rw [hDiv, hMod, Nat.zero_mul, Nat.add_zero, cumulativeEpochSupply]
      rw [Nat.add_assoc, ← Nat.succ_mul, Nat.succ_eq_add_one, hEqMod]

/-- Verified Theorem: For every block height `h : Nat` to infinity, `cumulativeBlockSupply h ≤ maxSupplyCap`. -/
theorem cumulative_block_supply_le_cap : CumulativeBlockSupplyLeCapStmt := by
  intro h
  rw [cumulative_block_supply_eq_partial h]
  have hModLe : h % halvingInterval ≤ halvingInterval :=
    Nat.le_of_lt (Nat.mod_lt h (by decide : 0 < halvingInterval))
  have hMulLe :
      (h % halvingInterval) * epochSubsidy (h / halvingInterval) ≤
      halvingInterval * epochSubsidy (h / halvingInterval) :=
    Nat.mul_le_mul_right _ hModLe
  have hStep :
      cumulativeEpochSupply (h / halvingInterval) +
        (h % halvingInterval) * epochSubsidy (h / halvingInterval) ≤
      cumulativeEpochSupply (h / halvingInterval + 1) := by
    simpa [cumulativeEpochSupply] using
      Nat.add_le_add_left hMulLe (cumulativeEpochSupply (h / halvingInterval))
  exact Nat.le_trans hStep (cumulative_epoch_supply_le_cap (h / halvingInterval + 1))

end MonetaryInvariants
