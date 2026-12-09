namespace Mersenne31

/-- The Mersenne31 prime modulus `p = 2^31 - 1 = 2147483647`. -/
def P : Nat := 2 ^ 31 - 1

/-- Single fast Mersenne31 bit-shift fold `(x & p) + (x >> 31)` with zero division instructions. -/
def reduceStep (x : Nat) : Nat :=
  (x &&& P) + (x >>> 31)

/--
  Exact division-free Mersenne31 reduction for any 62-bit product (`x < 2^62`, covering all
  products `a * b` of 31-bit field elements): two bit-shift folds followed by one final
  conditional subtraction of `P`.
-/
def fastReduce (x : Nat) : Nat :=
  let s1 := reduceStep x
  let s2 := reduceStep s1
  if P ≤ s2 then s2 - P else s2

/-- Exact Mersenne31 field addition for canonical elements `a, b < P`. -/
def add (a b : Nat) : Nat :=
  let s := a + b
  if P ≤ s then s - P else s

/-- Exact Mersenne31 field negation for canonical element `a < P`. -/
def neg (a : Nat) : Nat :=
  if a = 0 then 0 else P - a

/-- Exact Mersenne31 field subtraction for canonical elements `a, b < P`. -/
def sub (a b : Nat) : Nat :=
  if b ≤ a then a - b else (a + P) - b

/-- Exact Mersenne31 field multiplication via fast bit-shift reduction. -/
def mul (a b : Nat) : Nat :=
  fastReduce (a * b)

/-- Locked Statement 1: Single bit-shift fold `(x & P) + (x >> 31)` preserves residue mod `P` for all `x : Nat`. -/
def ReduceStepModStmt : Prop :=
  ∀ x : Nat, (reduceStep x) % P = x % P

/-- Locked Statement 2: Fast bit-shift reduction equals `Nat.mod x (2^31 - 1)` for all `x < 2^62`. -/
def FastReduceEqModStmt : Prop :=
  ∀ x : Nat, x < 2 ^ 62 → fastReduce x = x % P

/-- Locked Statement 3: Fast bit-shift reduction is closed in `[0, P)` for all `x < 2^62`. -/
def FastReduceClosureStmt : Prop :=
  ∀ x : Nat, x < 2 ^ 62 → fastReduce x < P

/-- Locked Statement 4: Closure of `add`, `sub`, `neg`, and `mul` on canonical field elements `< P`. -/
def FieldClosureStmt : Prop :=
  ∀ a b : Nat, a < P → b < P →
    add a b < P ∧ sub a b < P ∧ neg a < P ∧ mul a b < P

/-- Locked Statement 5: Commutativity of Mersenne31 addition and multiplication. -/
def FieldCommStmt : Prop :=
  ∀ a b : Nat, a < P → b < P →
    add a b = add b a ∧ mul a b = mul b a

/-- Locked Statement 6: Associativity of Mersenne31 addition and multiplication. -/
def FieldAssocStmt : Prop :=
  ∀ a b c : Nat, a < P → b < P → c < P →
    add (add a b) c = add a (add b c) ∧
    mul (mul a b) c = mul a (mul b c)

/-- Locked Statement 7: Left and right distributivity of multiplication over addition. -/
def FieldDistribStmt : Prop :=
  ∀ a b c : Nat, a < P → b < P → c < P →
    mul a (add b c) = add (mul a b) (mul a c) ∧
    mul (add a b) c = add (mul a c) (mul b c)

/-- Locked Statement 8: Additive identity, multiplicative identity, negation inverse, and subtraction cancellation. -/
def FieldIdentityInverseStmt : Prop :=
  ∀ a b : Nat, a < P → b < P →
    add a 0 = a ∧
    add 0 a = a ∧
    mul a 1 = a ∧
    mul 1 a = a ∧
    add a (neg a) = 0 ∧
    sub a b = add a (neg b) ∧
    add (sub a b) b = a

end Mersenne31
