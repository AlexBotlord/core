namespace CoreLemmas

/-- Recursive sum of natural-number monetary amounts. -/
def sumAmounts : List Nat → Nat
  | [] => 0
  | v :: vs => v + sumAmounts vs

/-- Pure list duplicate-freeness predicate without external library imports. -/
def noDuplicates : List Nat → Prop
  | [] => True
  | x :: xs => x ∉ xs ∧ noDuplicates xs

theorem sumAmounts_nil : sumAmounts [] = 0 := rfl

theorem sumAmounts_cons (v : Nat) (vs : List Nat) :
    sumAmounts (v :: vs) = v + sumAmounts vs := rfl

theorem sumAmounts_append (xs ys : List Nat) :
    sumAmounts (xs ++ ys) = sumAmounts xs + sumAmounts ys := by
  induction xs with
  | nil => simp [sumAmounts]
  | cons x xs ih => simp [sumAmounts, ih, Nat.add_assoc]

end CoreLemmas
