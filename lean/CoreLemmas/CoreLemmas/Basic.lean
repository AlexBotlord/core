namespace CoreLemmas

/-- Total basis points representing 100% capacity. -/
def totalBps : Nat := 10000

/-- Fixed 20% (2,000 bps) L1 capacity reserved for L2 state-channel disputes (`genesis_spec.md` Section 2.3). -/
def reservedDisputeBps : Nat := 2000

/-- Recursive sum of note values in an epoch transition. -/
def sumValues : List Nat → Nat
  | [] => 0
  | v :: vs => v + sumValues vs

/-- Pure list duplicate-freeness predicate without external library imports. -/
def noDuplicates : List Nat → Prop
  | [] => True
  | x :: xs => x ∉ xs ∧ noDuplicates xs

theorem sumValues_nil : sumValues [] = 0 := rfl

theorem sumValues_cons (v : Nat) (vs : List Nat) :
    sumValues (v :: vs) = v + sumValues vs := rfl

theorem reserved_bps_le_total : reservedDisputeBps ≤ totalBps := by
  decide

end CoreLemmas
