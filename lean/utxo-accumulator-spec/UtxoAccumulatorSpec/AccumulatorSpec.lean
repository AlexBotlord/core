import CoreLemmas

namespace UtxoAccumulator

/-- Deterministic epoch value transition accounting (shielded UTXO inputs, outputs, and scheduled emission). -/
structure EpochValueTransition where
  inputNotes : List Nat
  emission : Nat
  outputNotes : List Nat
  deriving Repr, DecidableEq

/-- Value conservation predicate: total output value equals total spent input value plus deterministic epoch emission. -/
def ValidValueTransition (t : EpochValueTransition) : Prop :=
  CoreLemmas.sumValues t.outputNotes = CoreLemmas.sumValues t.inputNotes + t.emission

/-- Nullifier spend-set transition ensuring spent nullifiers are fresh against prior accumulator history. -/
structure NullifierTransition where
  priorNullifiers : List Nat
  epochNullifiers : List Nat
  deriving Repr, DecidableEq

/-- Freshness predicate: no epoch nullifier exists in prior spent nullifiers, and epoch nullifiers contain no duplicates. -/
def ValidNullifierBatch (nt : NullifierTransition) : Prop :=
  (∀ n, n ∈ nt.epochNullifiers → n ∉ nt.priorNullifiers) ∧
  CoreLemmas.noDuplicates nt.epochNullifiers

/-- Frozen Spec Statement 1 (`genesis_spec.md` Section 4): `conservation_of_value_per_epoch`. -/
def ConservationOfValuePerEpochStmt : Prop :=
  ∀ (t : EpochValueTransition),
    ValidValueTransition t →
    CoreLemmas.sumValues t.outputNotes ≤ CoreLemmas.sumValues t.inputNotes + t.emission ∧
    CoreLemmas.sumValues t.inputNotes + t.emission ≤ CoreLemmas.sumValues t.outputNotes

/-- Frozen Spec Statement 2 (`genesis_spec.md` Section 4): `no_double_spend_via_nullifier`. -/
def NoDoubleSpendViaNullifierStmt : Prop :=
  ∀ (nt : NullifierTransition) (n : Nat),
    ValidNullifierBatch nt →
    n ∈ nt.epochNullifiers →
    n ∉ nt.priorNullifiers

end UtxoAccumulator
