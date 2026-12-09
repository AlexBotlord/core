import MonetaryInvariants

namespace OpenChallenges

/--
Challenge 02 (Tier T1 — Est. ~20k tokens):
Prove that `MonetaryInvariants.cumulativeBlockSupply` is monotonically non-decreasing with block height.
Do NOT modify the theorem signature; replace `sorry` with a complete proof using only standard axioms.
-/
theorem cumulative_block_supply_mono (h1 h2 : Nat) (hLe : h1 ≤ h2) :
    MonetaryInvariants.cumulativeBlockSupply h1 ≤
    MonetaryInvariants.cumulativeBlockSupply h2 := by
  sorry

end OpenChallenges
